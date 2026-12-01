//! These fixtures never call publication or award credit. The caller supplies
//! the exact core binary; kernel tests additionally need a prepared Linux slot.
mod support;
use mathesis_layer::{
    harness,
    layout::{self, Layer},
    util::*,
};
use serde_json::{json as v, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

const ID: &str = "binomial-smoke";
const REPO: &str = "fixture/mathesis-paper-harness";

fn layer() -> Layer {
    Layer::new(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_owned(),
    )
    .unwrap()
}
fn demo(name: &str) -> String {
    fs::read_to_string(harness::assets(&layer()).join("demo").join(name)).unwrap()
}
fn checker() -> Option<PathBuf> {
    let path = std::env::var_os("MATHESIS_TEST_PAPER_HARNESS").map(PathBuf::from);
    if path.is_none() {
        eprintln!("SKIPPED live core replay: supply MATHESIS_TEST_PAPER_HARNESS at harness.lock.json's exact revision");
    }
    path.map(|p| {
        let source = std::env::var_os("MATHESIS_TEST_PAPER_HARNESS_SOURCE")
            .map(PathBuf::from)
            .expect(
                "supply the exact clean MATHESIS_TEST_PAPER_HARNESS_SOURCE for the trusted binary",
            );
        // Reuse the production trust boundary; do not build or install here.
        let root = tempfile::tempdir().unwrap();
        harness::binary(&layer(), root.path(), Some(&source), Some(&p)).unwrap()
    })
}
fn ok(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
fn git(root: &Path, args: &[&str]) -> String {
    ok(Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.name=Non-credit harness fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .output()
        .unwrap())
    .trim()
    .to_owned()
}
fn commit(root: &Path) -> String {
    git(root, &["add", "."]);
    git(
        root,
        &["commit", "-qm", "non-credit isolated harness fixture"],
    );
    git(root, &["rev-parse", "HEAD"])
}
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    entries(root)
        .unwrap()
        .into_iter()
        .filter(|p| p.is_file())
        .map(|p| {
            (
                p.strip_prefix(root).unwrap().to_owned(),
                fs::read(p).unwrap(),
            )
        })
        .collect()
}
// Write original command output before asserting, including on a failed run.
// These are engineering artifacts, never publication or credit receipts.
fn output_directory(case: &str) -> (tempfile::TempDir, PathBuf) {
    let temporary = tempfile::tempdir().unwrap();
    let directory = std::env::var_os("MATHESIS_TEST_HARNESS_EVIDENCE")
        .map(|root| PathBuf::from(root).join(case))
        .unwrap_or_else(|| temporary.path().to_owned());
    fs::create_dir_all(&directory).unwrap();
    (temporary, directory)
}
fn record_command(directory: &Path, name: &str, output: &Output) {
    fs::write(directory.join(format!("{name}.stdout.log")), &output.stdout).unwrap();
    fs::write(directory.join(format!("{name}.stderr.log")), &output.stderr).unwrap();
    write_json(
        &directory.join(format!("{name}.status.json")),
        &v!({"success":output.status.success(),"exit_code":output.status.code()}),
    )
    .unwrap();
}
fn preserve_fixture(repo: &Path, directory: &Path) {
    for path in entries(repo).unwrap() {
        let name = path.strip_prefix(repo).unwrap();
        if path.is_file() && !name.starts_with(".git") {
            let destination = directory.join("fixture").join(name);
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            fs::copy(path, destination).unwrap();
        }
    }
}
#[test]
fn asset_lock_is_complete_and_stages_have_one_existing_authority() {
    let layer = layer();
    let lock = harness::lock(&layer).unwrap();
    let workflow = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../.github/workflows/layer-mathesis-check.yml"),
    )
    .unwrap();
    assert!(workflow.contains(&format!(
        "          ref: {}\n",
        string(&lock["core"]["revision"]).unwrap()
    )));
    assert!(workflow.contains(&format!(
        "          toolchain: {}\n",
        string(&lock["core"]["rust_toolchain"]).unwrap()
    )));
    assert!(lock["files"].as_object().unwrap().len() >= 17);
    for path in entries(&harness::assets(&layer)).unwrap() {
        if path.is_file() && path.file_name().unwrap() != "harness.lock.json" {
            let name = path
                .strip_prefix(harness::assets(&layer))
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            assert!(lock["files"].get(&name).is_some(), "unlocked {name}");
        }
    }
    let stages = json(&harness::assets(&layer).join("stages.json")).unwrap();
    assert_eq!(stages["registry"], "lean/targets.json");
    assert_eq!(stages["demo"]["credit"], false);
    assert_eq!(stages["demo"]["published_target"], false);
    assert!(demo("lakefile.toml").starts_with(
        &fs::read_to_string(harness::assets(&layer).join("profiles/mathlib/lakefile.toml"))
            .unwrap()
    ));
    assert_eq!(
        demo("lean-toolchain"),
        fs::read_to_string(harness::assets(&layer).join("profiles/mathlib/lean-toolchain"))
            .unwrap()
    );
}
#[test]
fn prebuilt_checker_requires_exact_external_source_before_execution() {
    let root = tempfile::tempdir().unwrap();
    let untrusted_binary = root.path().join("must-not-run");
    write(&untrusted_binary, "not an executable").unwrap();
    let error = harness::binary(&layer(), root.path(), None, Some(&untrusted_binary))
        .unwrap_err()
        .to_string();
    assert!(error.contains("requires its exact clean --checker-source"));
    let canonical_root = root.path().canonicalize().unwrap();
    let error = harness::binary(
        &layer(),
        &canonical_root,
        Some(&canonical_root),
        Some(&untrusted_binary),
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("source must be outside"));
    assert!(!root.path().join(".cache").exists());
}
#[test]
fn real_core_setup_exports_both_profiles_preserves_authored_work_and_refuses_conflicts() {
    let Some(checker) = checker() else {
        return;
    };
    for profile in ["mathlib", "trureturing"] {
        let root = tempfile::tempdir().unwrap();
        write(
            &root.path().join("paper.json"),
            "untouched publisher source",
        )
        .unwrap();
        let result =
            harness::install_with(&layer(), root.path(), &checker, REPO, "main", profile, true)
                .unwrap();
        assert_eq!(result["research_ready"], false);
        let registry = json(&root.path().join("lean/targets.json")).unwrap();
        assert_eq!(registry["auto_merge"], true);
        assert_eq!(registry["targets"], v!({}));
        assert!(registry["primary"].is_null());
        for name in ["README.md", "PROPOSITION.md", "PROOF_SUBMISSION.md"] {
            assert_eq!(
                fs::read(root.path().join("lean").join(name)).unwrap(),
                fs::read(harness::assets(&layer()).join("guides").join(name)).unwrap()
            );
        }
        assert_eq!(
            fs::read_to_string(root.path().join("lean/demo/Target.lean")).unwrap(),
            demo("Target.lean")
        );
        write(
            &root.path().join("lean/proofs/authored/Solution.lean"),
            "preserve local work",
        )
        .unwrap();
        let before = snapshot(root.path());
        harness::install_with(&layer(), root.path(), &checker, REPO, "main", profile, true)
            .unwrap();
        assert_eq!(snapshot(root.path()), before);
        assert!(harness::install_with(
            &layer(),
            root.path(),
            &checker,
            REPO,
            "main",
            profile,
            false
        )
        .is_err());
        assert_eq!(snapshot(root.path()), before);
    }
    let root = tempfile::tempdir().unwrap();
    write(
        &root.path().join(".github/workflows/paper-proof.yml"),
        "owner customization",
    )
    .unwrap();
    let before = snapshot(root.path());
    assert!(harness::install_with(
        &layer(),
        root.path(),
        &checker,
        REPO,
        "main",
        "mathlib",
        false
    )
    .is_err());
    assert_eq!(
        snapshot(root.path()),
        before,
        "conflict must not leave a partial overlay"
    );
}

#[cfg(unix)]
fn template_fixture() -> tempfile::TempDir {
    use std::os::unix::fs::symlink;

    // Copy the actual shipped inventory and front, not a hand-written paper or
    // layout allowlist. A caller may supply the pristine published snapshot;
    // otherwise the existing CI replays the candidate template inventory.
    let source = std::env::var_os("MATHESIS_TEST_PAPER_TEMPLATE")
        .map(PathBuf::from)
        .unwrap_or_else(support::source_root);
    let root = tempfile::tempdir().unwrap();
    let (mut names, _, metadata) = layout::machinery(&source).unwrap();
    names.extend(metadata);
    names.extend(
        strings(&layer().rules().unwrap()["front"])
            .unwrap()
            .into_iter()
            .filter(|name| source.join(name).is_file()),
    );
    for name in names {
        let original = source.join(&name);
        let destination = root.path().join(&name);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        if original.is_symlink() {
            symlink(fs::read_link(original).unwrap(), destination).unwrap();
        } else {
            fs::copy(original, destination).unwrap();
        }
    }
    for slug in strings(&layer().rules().unwrap()["reference_books"]).unwrap() {
        let reference = source.join("books").join(&slug);
        if reference.is_dir() {
            support::copy_tree(&reference, &root.path().join("books").join(slug));
        }
    }
    root
}

#[test]
#[cfg(unix)]
fn real_core_setup_from_pristine_template_owns_standalone_layout_and_preserves_inputs() {
    let Some(checker) = checker() else {
        return;
    };
    let source = PathBuf::from(std::env::var_os("MATHESIS_TEST_PAPER_HARNESS_SOURCE").unwrap());
    for profile in ["mathlib", "trureturing"] {
        let root = template_fixture();
        let root = root.path();
        let setup = || {
            support::cli(
                root,
                &[
                    "harness-setup",
                    "--repository",
                    REPO,
                    "--profile",
                    profile,
                    "--checker-source",
                    source.to_str().unwrap(),
                    "--checker-binary",
                    checker.to_str().unwrap(),
                ],
            )
        };
        let check = || support::cli(root, &["check", "--layout-only"]);
        let rejects = |name: &str, bytes: &str, message: &str| {
            write(&root.join(name), bytes).unwrap();
            let output = check();
            assert!(
                !output.status.success(),
                "unexpected layout acceptance: {name}"
            );
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(message),
                "{name}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            fs::remove_file(root.join(name)).unwrap();
        };
        ok(check());
        let original = snapshot(root);
        // No registry: ordinary uninstantiated templates still reject authored
        // proof files and the reserved workflows, even with an environment dir.
        rejects(
            "lean/proofs/authored/Solution.lean",
            "-- Uninstantiated proof fixture\n",
            "requires a selected paper or installed target registry",
        );
        fs::remove_dir_all(root.join("lean")).unwrap();
        write(&root.join("lean/environment/lean-toolchain"), "fixture\n").unwrap();
        assert!(!check().status.success());
        fs::remove_dir_all(root.join("lean")).unwrap();
        rejects(
            ".github/workflows/paper-proof.yml",
            "name: Uninstantiated proof fixture\n",
            "owns this proof workflow file",
        );

        // Exercise the actual setup command's all-or-nothing conflict handling.
        write(
            &root.join(".github/workflows/paper-publish.yml"),
            "name: Existing owner workflow\n",
        )
        .unwrap();
        let conflict = snapshot(root);
        let output = setup();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr)
            .contains("preserving different existing .github/workflows/paper-publish.yml"));
        assert_eq!(snapshot(root), conflict);
        fs::remove_file(root.join(".github/workflows/paper-publish.yml")).unwrap();
        assert_eq!(snapshot(root), original);

        let result: Value = serde_json::from_str(&ok(setup())).unwrap();
        assert_eq!(result["stage"], "workspace-installed");
        assert_eq!(result["research_ready"], false);
        assert_eq!(result["auto_merge"], false);
        let registry_path = root.join("lean/targets.json");
        let registry = json(&registry_path).unwrap();
        assert_eq!(registry["targets"], v!({}));
        assert_eq!(registry["auto_merge"], false);
        ok(check());
        for (name, bytes) in &original {
            assert_eq!(&fs::read(root.join(name)).unwrap(), bytes, "{name:?}");
        }
        for name in ["paper.json", ".mathesis"] {
            assert!(!root.join(name).exists(), "setup must not invent {name}");
        }
        // Layout ownership does not create catalog/release readiness.
        let output = support::cli(root, &["check", "--complete"]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr)
            .contains("unfilled template cannot prepare a paper release"));

        write(
            &root.join("lean/proofs/authored/Solution.lean"),
            "-- Authored work; no admitted target or proof credit\n",
        )
        .unwrap();
        write(
            &root.join("lean/preparation/authored/source.md"),
            "Original author source retained for later review.\n",
        )
        .unwrap();
        let installed = snapshot(root);
        let repeated: Value = serde_json::from_str(&ok(setup())).unwrap();
        assert_eq!(repeated["research_ready"], false);
        assert_eq!(snapshot(root), installed);
        ok(check());

        rejects("unexpected.txt", "unowned\n", "unknown root entry");
        rejects(
            ".github/workflows/unowned.yml",
            "name: Unowned\n",
            "not listed in an installed template manifest",
        );
        rejects(
            "lean/proofs/authored/preparation.log",
            "debris\n",
            "preparation debris",
        );
        rejects(
            "paper.pdf",
            "unregistered record\n",
            "unlisted in .mathesis/generated.json",
        );
        write(&root.join("books/unselected/book.toml"), "fixture\n").unwrap();
        assert!(!check().status.success());
        fs::remove_dir_all(root.join("books/unselected")).unwrap();
        // Environment/workflow files alone cannot instantiate the proof layout.
        let registry_bytes = fs::read(&registry_path).unwrap();
        fs::remove_file(&registry_path).unwrap();
        assert!(!check().status.success());
        fs::create_dir(&registry_path).unwrap();
        assert!(!check().status.success());
        fs::remove_dir(&registry_path).unwrap();
        fs::write(&registry_path, registry_bytes).unwrap();
        ok(check());
        assert_eq!(snapshot(root), installed);
    }
}

#[test]
#[cfg(unix)]
#[ignore = "external opt-in: needs prepared Mise and downloads the official pinned runner"]
fn real_engineering_first_use_reports_inner_layout_success() {
    let checker = checker().expect("MATHESIS_TEST_PAPER_HARNESS is required");
    let source = PathBuf::from(std::env::var_os("MATHESIS_TEST_PAPER_HARNESS_SOURCE").unwrap());
    let mise =
        PathBuf::from(std::env::var_os("MATHESIS_TEST_MISE").expect("prepared Mise required"))
            .canonicalize()
            .unwrap();
    let paper_fixture = template_fixture();
    let root = paper_fixture.path().canonicalize().unwrap();
    let original = snapshot(&root);
    let (_temporary, evidence) = output_directory("real-engineering-first-use");
    let setup = |name: &str| {
        let output = support::cli(
            &root,
            &[
                "harness-setup",
                "--repository",
                REPO,
                "--checker-source",
                source.to_str().unwrap(),
                "--checker-binary",
                checker.to_str().unwrap(),
            ],
        );
        record_command(&evidence, name, &output);
        preserve_fixture(&root, &evidence);
        let result: Value = serde_json::from_str(&ok(output)).unwrap();
        assert_eq!(result["stage"], "workspace-installed");
        assert_eq!(result["research_ready"], false);
        result
    };
    setup("native-setup");
    for (name, bytes) in &original {
        assert_eq!(&fs::read(root.join(name)).unwrap(), bytes, "{name:?}");
    }
    write(
        &root.join("lean/proofs/authored/Solution.lean"),
        "-- Authored fixture; no admitted target or proof credit\n",
    )
    .unwrap();
    write(
        &root.join("lean/preparation/authored/source.md"),
        "Original authored source retained for later admission.\n",
    )
    .unwrap();
    let installed = snapshot(&root);
    let checker_before = (
        digest(&checker).unwrap(),
        fs::metadata(&checker).unwrap().modified().unwrap(),
    );
    let engineering = root.join("lean/engineering");
    // Keep all Mise storage/trust private, outside the paper inventory. Forward
    // HOME unchanged and inherit no credentials, model settings or tool overrides.
    let mise_fixture = tempfile::tempdir().unwrap();
    let private = mise_fixture.path().canonicalize().unwrap();
    let home = std::env::var_os("HOME").expect("caller HOME required");
    let path = std::env::join_paths(
        [mise.parent().unwrap().to_owned()]
            .into_iter()
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let mise_command = || {
        let mut command = Command::new(&mise);
        command
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &path)
            .env("MATHESIS_LAYER_BIN", env!("CARGO_BIN_EXE_mathesis-layer"))
            .env("MATHESIS_LAYER_NO_BUILD", "1")
            .env("MISE_CEILING_PATHS", &root)
            .env("MISE_TRUSTED_CONFIG_PATHS", &engineering)
            .env(
                "MISE_GLOBAL_CONFIG_FILE",
                private.join("config/config.toml"),
            )
            .env("MISE_GLOBAL_CONFIG_ROOT", private.join("config"))
            .env(
                "MISE_SYSTEM_CONFIG_FILE",
                private.join("system/config.toml"),
            )
            .env("TMPDIR", private.join("tmp"))
            .current_dir(&root)
            .arg("-C")
            .arg(&engineering);
        for (key, directory) in [
            ("MISE_CONFIG_DIR", "config"),
            ("MISE_DATA_DIR", "data"),
            ("MISE_CACHE_DIR", "cache"),
            ("MISE_STATE_DIR", "state"),
            ("MISE_TMP_DIR", "tmp"),
            ("MISE_SYSTEM_CONFIG_DIR", "system"),
            ("MISE_SYSTEM_DATA_DIR", "system-data"),
            ("MISE_SYSTEM_PLUGINS_DIRS", "system-plugins"),
        ] {
            fs::create_dir_all(private.join(directory)).unwrap();
            command.env(key, private.join(directory));
        }
        command
    };
    // Mise 2026.12.0 handles --version only as the sole argument. Use the
    // version subcommand with the shared -C and isolated environment above.
    let version = mise_command().arg("version").output().unwrap();
    record_command(&evidence, "mise-version", &version);
    let version = ok(version);
    assert!(version.starts_with("2026.12.0 "), "{version}");
    let pins: toml::Value = toml::from_str(
        &fs::read_to_string(engineering.join(".config/mise/conf.d/chrono-harness.toml")).unwrap(),
    )
    .unwrap();
    let runner = &pins["tools"]["http:chrono-harness"];
    let platform = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "linux-x64",
        ("macos", "aarch64") => "macos-arm64",
        _ => panic!("use an officially pinned runner platform"),
    };
    let runner_sha256 = runner["platforms"][platform]["checksum"]
        .as_str()
        .unwrap()
        .strip_prefix("sha256:")
        .unwrap();
    let mut frames = Vec::new();
    for attempt in 1..=2 {
        setup(&format!("native-setup-repeat-{attempt}"));
        let output = mise_command()
            .args(["run", "harness-setup"])
            .output()
            .unwrap();
        record_command(&evidence, &format!("official-install-{attempt}"), &output);
        ok(output);
        let output = mise_command()
            .args(["which", "chrono-harness"])
            .output()
            .unwrap();
        record_command(&evidence, &format!("runner-path-{attempt}"), &output);
        let executable = PathBuf::from(ok(output).trim()).canonicalize().unwrap();
        assert!(executable.starts_with(&private));
        assert_eq!(digest(&executable).unwrap(), runner_sha256);
        let output = mise_command()
            .args([
                "exec",
                "--",
                "sh",
                "-c",
                "test \"$HOME\" = \"$1\" && pwd -P",
                "fixture",
            ])
            .arg(&home)
            .output()
            .unwrap();
        record_command(&evidence, &format!("child-context-{attempt}"), &output);
        assert_eq!(ok(output).trim(), engineering.to_str().unwrap());

        // Execute the shipped CommandSpec without rewriting it. Per alpha.32's
        // documented frame, outer zero alone says nothing about inner success.
        let output = mise_command()
            .args(["exec", "--", "chrono-harness", "run-command-v1"])
            .stdin(fs::File::open(engineering.join("paper-layout.json")).unwrap())
            .output()
            .unwrap();
        record_command(&evidence, &format!("paper-layout-{attempt}"), &output);
        preserve_fixture(&root, &evidence);
        assert!(output.status.success(), "{output:?}");
        let end = output.stdout.iter().position(|b| *b == b'\n').unwrap();
        let header: Value = serde_json::from_slice(&output.stdout[..end]).unwrap();
        let stdout_length = usize::try_from(header["stdout_length"].as_u64().unwrap()).unwrap();
        let stderr_length = usize::try_from(header["stderr_length"].as_u64().unwrap()).unwrap();
        let body = &output.stdout[end + 1..];
        assert_eq!(body.len(), stdout_length + stderr_length);
        let (stdout, stderr) = body.split_at(stdout_length);
        assert_eq!(header["exit_code"], 0, "{header}: {output:?}");
        assert_eq!(stdout, b"Mathesis layout: four zones OK\n");
        assert_eq!(stderr, b"");
        frames
            .push(v!({"attempt":attempt,"process_exit_code":output.status.code(),"header":header}));
        assert!(!root.join("paper.json").exists());
        let registry = json(&root.join("lean/targets.json")).unwrap();
        assert_eq!(registry["targets"], v!({}));
        assert!(registry["primary"].is_null());
        assert_eq!(registry["auto_merge"], false);
        assert_eq!(
            snapshot(&root),
            installed,
            "preserve authored work and all pins"
        );
    }
    assert_eq!(
        (
            digest(&checker).unwrap(),
            fs::metadata(&checker).unwrap().modified().unwrap()
        ),
        checker_before
    );
    // This receipt exists only after all positive assertions. CI requires it so
    // a misspelled --exact test filter cannot pass by selecting zero tests.
    write_json(
        &evidence.join("receipt.json"),
        &v!({"status":"passed","credit":false,"research_ready":false,
            "paper_json_present":false,"targets":{},"repeat_preserved":true,
            "child_home_forwarded":true,"working_directory":engineering,
            "core_revision":harness::lock(&layer()).unwrap()["core"]["revision"],
            "mise_version":version.trim(),"runner_version":runner["version"].as_str().unwrap(),
            "runner_sha256":runner_sha256,"frames":frames}),
    )
    .unwrap();
}

#[cfg(unix)]
fn launcher_fixture(root: &Path) -> PathBuf {
    let assets = layer().assets;
    let installed = root.join("docs/layer-mathesis");
    for path in entries(&assets).unwrap() {
        let name = path.strip_prefix(&assets).unwrap();
        if path.is_file()
            && (name.starts_with("harness")
                || name.starts_with("native/src")
                || [
                    "mathesis",
                    "LAYOUT.md",
                    "native/Cargo.toml",
                    "native/Cargo.lock",
                    "native/build.rs",
                    "native/legacy-site-hooks.json",
                ]
                .iter()
                .any(|n| name == Path::new(n)))
        {
            write(&installed.join(name), fs::read(&path).unwrap()).unwrap();
        }
    }
    installed.join("mathesis")
}

#[cfg(unix)]
fn clean_launcher(root: &Path, launcher: &Path, parent_path: &Path) -> Command {
    let mut command = Command::new("/bin/bash");
    command
        .env_clear()
        .env("HOME", std::env::var_os("HOME").unwrap())
        .env("PATH", parent_path)
        .env("MATHESIS_LAYER_NO_BUILD", "1")
        .env("CARGO_NET_OFFLINE", "true")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .current_dir(root)
        .arg(launcher);
    command
}

#[test]
#[cfg(unix)]
fn clean_parent_replays_private_rust_through_cached_and_supplied_runtimes() {
    use std::os::unix::fs::symlink;

    let Some(checker) = checker() else {
        return;
    };
    // Keep the supported host utilities and C linker available while excluding
    // every Rust path, including machines that package Cargo in /usr/bin.
    let parent_tools = tempfile::tempdir().unwrap();
    for name in ["dirname", "cat", "cut", "git", "cc", "as", "ld", "ar"]
        .into_iter()
        .chain(if cfg!(target_os = "macos") {
            Some("xcrun")
        } else {
            None
        })
    {
        let executable = ok(Command::new("/bin/sh")
            .args(["-c", "command -v \"$1\"", "fixture", name])
            .output()
            .unwrap());
        symlink(executable.trim(), parent_tools.path().join(name)).unwrap();
    }
    let sha = ok(Command::new("/bin/sh")
        .args(["-c", "command -v sha256sum || command -v shasum"])
        .output()
        .unwrap());
    let sha = Path::new(sha.trim());
    symlink(sha, parent_tools.path().join(sha.file_name().unwrap())).unwrap();
    // Reuse the caller's release target and installed Rust. Private-home aliases
    // change lexical registry source paths in Cargo fingerprints, so a target
    // prepared under global homes is not yet this private user's warm cache.
    // One initial setup below prepares it in the same environment as replay,
    // without a second installation, source download or target directory.
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".cargo"))
        .canonicalize()
        .unwrap();
    let rustup_home = std::env::var_os("RUSTUP_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".rustup"))
        .canonicalize()
        .unwrap();
    let source = PathBuf::from(std::env::var_os("MATHESIS_TEST_PAPER_HARNESS_SOURCE").unwrap());
    let lock = harness::lock(&layer()).unwrap();
    let revision = string(&lock["core"]["revision"]).unwrap();
    let toolchain = string(&lock["core"]["rust_toolchain"]).unwrap();
    let installed_toolchains = || {
        ok(Command::new(cargo_home.join("bin/rustup"))
            .env("RUSTUP_HOME", &rustup_home)
            .args(["toolchain", "list"])
            .output()
            .unwrap())
    };
    let toolchains_before = installed_toolchains();
    assert!(
        toolchains_before.lines().any(|line| {
            line.split_whitespace()
                .next()
                .is_some_and(|name| name == toolchain || name.starts_with(&format!("{toolchain}-")))
        }),
        "prepare the locked core Rust toolchain before this no-install replay"
    );
    assert_eq!(checker.parent().unwrap().file_name().unwrap(), "release");
    let target = checker.parent().unwrap().parent().unwrap();
    let runtime = Path::new(env!("CARGO_BIN_EXE_mathesis-layer"));
    let identity = ok(Command::new(runtime)
        .arg("runtime-identity")
        .output()
        .unwrap());

    // Both layer routes replay one private user's setup. Keep the source path,
    // private homes and shared target identical throughout this fixture.
    let (root, _) = fixture(&checker);
    let root = root.path();
    let launcher = launcher_fixture(root);
    assert!(!Command::new("/bin/bash")
        .env_clear()
        .env("PATH", parent_tools.path())
        .args([
            "-c",
            "command -v cargo || command -v rustup || command -v rustc",
        ])
        .output()
        .unwrap()
        .status
        .success());
    let private = root.join(".cache/mathesis-rust");
    fs::create_dir_all(&private).unwrap();
    symlink(&cargo_home, private.join("cargo")).unwrap();
    symlink(&rustup_home, private.join("rustup")).unwrap();
    let cached_runtime = root.join(format!(
        ".cache/mathesis-layer/{}/target/release/mathesis-layer",
        identity.trim()
    ));
    fs::create_dir_all(cached_runtime.parent().unwrap()).unwrap();
    symlink(runtime, &cached_runtime).unwrap();
    let core_cache = root.join(format!(".cache/mathesis-paper-harness/{revision}"));
    fs::create_dir_all(&core_cache).unwrap();
    symlink(&source, core_cache.join("source")).unwrap();

    let call = |supplied_runtime| {
        let mut command = clean_launcher(root, &launcher, parent_tools.path());
        command.env("CARGO_TARGET_DIR", target);
        if supplied_runtime {
            command.env("MATHESIS_LAYER_BIN", runtime);
        }
        command
    };
    write(
        &root.join(format!("lean/proofs/{ID}/Solution.lean")),
        demo("Solution.lean"),
    )
    .unwrap();
    let before = snapshot(root);
    let (_temporary, evidence) = output_directory("clean-parent-private-rust");
    let preparation = call(false)
        .args(["harness-setup", "--repository", REPO])
        .output()
        .unwrap();
    record_command(&evidence, "fixture-preparation", &preparation);
    ok(preparation);
    eprintln!(
        "Completed one-time private-environment fixture preparation in the shared target; Cargo may compile during this preparation. Replay assertions start here."
    );
    assert_eq!(
        snapshot(root),
        before,
        "initial setup preserves paper bytes"
    );
    let checker_before = (
        digest(&checker).unwrap(),
        fs::metadata(&checker).unwrap().modified().unwrap(),
    );
    // The adapter captures successful Cargo output. Inspect its actual build
    // fingerprints, including invocation timestamps, instead of treating empty
    // wrapper stderr as evidence that Cargo compiled nothing.
    let fingerprints = || {
        entries(&target.join("release/.fingerprint"))
            .unwrap()
            .into_iter()
            .filter(|path| path.is_file())
            .map(|path| {
                let state = (
                    digest(&path).unwrap(),
                    fs::metadata(&path).unwrap().modified().unwrap(),
                );
                (path, state)
            })
            .collect::<Vec<_>>()
    };
    let fingerprints_before = fingerprints();
    assert!(!fingerprints_before.is_empty());
    let replay = |name: &str, command: &mut Command| {
        let output = command.output().unwrap();
        record_command(&evidence, name, &output);
        let stdout = ok(output);
        assert!(
            fingerprints() == fingerprints_before,
            "{name}: warm replay must preserve Cargo fingerprints and invocation timestamps"
        );
        assert_eq!(
            (
                digest(&checker).unwrap(),
                fs::metadata(&checker).unwrap().modified().unwrap()
            ),
            checker_before,
            "{name}: the private-environment checker must not rebuild"
        );
        stdout
    };

    for supplied_runtime in [false, true] {
        let route = if supplied_runtime {
            "supplied"
        } else {
            "cached"
        };
        let before_setup = snapshot(root);
        for attempt in 1..=2 {
            replay(
                &format!("{route}-setup-{attempt}"),
                call(supplied_runtime).args(["harness-setup", "--repository", REPO]),
            );
        }
        assert_eq!(
            snapshot(root),
            before_setup,
            "setup replay must preserve all authored paper bytes"
        );
        let prepared = replay(
            &format!("{route}-paper-prepare"),
            call(supplied_runtime).args(["harness", "paper-prepare", ".", ID]),
        );
        assert!(!prepared.trim().is_empty());
        let workspace = root.join(format!("lean/.proof-work/{ID}"));
        assert_eq!(
            workspace.join("Solution.lean").canonicalize().unwrap(),
            root.join(format!("lean/proofs/{ID}/Solution.lean"))
                .canonicalize()
                .unwrap()
        );
        assert_eq!(
            fs::read(workspace.join("PROOF_SUBMISSION.md")).unwrap(),
            fs::read(harness::assets(&layer()).join("guides/PROOF_SUBMISSION.md")).unwrap()
        );
        assert_eq!(
            fs::read_to_string(root.join(format!("lean/proofs/{ID}/Solution.lean"))).unwrap(),
            demo("Solution.lean")
        );
        for (name, bytes) in &before {
            assert_eq!(
                fs::read(root.join(name)).unwrap(),
                *bytes,
                "{route}: preparation preserves existing {}",
                name.display()
            );
        }
    }
    // Explicit checker mode must still work without any Rust environment.
    fs::remove_file(private.join("cargo")).unwrap();
    fs::remove_file(private.join("rustup")).unwrap();
    for supplied_runtime in [false, true] {
        ok(call(supplied_runtime)
            .args(["harness-setup", "--repository", REPO, "--checker-source"])
            .arg(&source)
            .arg("--checker-binary")
            .arg(&checker)
            .output()
            .unwrap());
    }
    // NO_BUILD still fails on a cache miss instead of bootstrapping.
    fs::remove_file(&cached_runtime).unwrap();
    let missing = clean_launcher(root, &launcher, parent_tools.path())
        .arg("runtime-identity")
        .output()
        .unwrap();
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("native runtime is absent"));
    assert_eq!(fs::read_dir(&private).unwrap().count(), 0);
    assert_eq!(
        installed_toolchains(),
        toolchains_before,
        "no toolchain installation or pin change"
    );
}

/// Strict native proposal/audit wire data for this synthetic identity. These
/// annotations are test input; the layer implements no competing validator.
fn fixture(checker: &Path) -> (tempfile::TempDir, String) {
    fixture_profile(checker, "mathlib")
}
fn fixture_profile(checker: &Path, profile: &str) -> (tempfile::TempDir, String) {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path();
    git(repo, &["init", "-q", "--initial-branch=main"]);
    let source = demo("Source.md");
    write(&repo.join("source.md"), &source).unwrap();
    let source_revision = commit(repo);
    harness::install_with(&layer(), repo, checker, REPO, "main", profile, false).unwrap();
    let lean = demo("Target.lean");
    let source_binding = v!({"revision":source_revision,"path":"source.md","sha256":hash(source.as_bytes()),"locator":"Complete non-credit binomial smoke statement","authors":["Synthetic engineering fixture"],"prior_credit":"Classical binomial identity; synthetic protocol example, no research or contribution credit"});
    let scope = v!({"source_sha256":hash(source.as_bytes()),"target_digest":hash(lean.as_bytes()),"preparer":"synthetic-fixture-author","reviewer":"synthetic-fixture-audit",
        "domains":"Both universally quantified variables range over the integers, with ordinary ring operations.",
        "boundary_cases":"Zero, negative integers and the cancelling case a = -b are included without restrictions.",
        "nonvacuity":"There are no premises; a = b = 1 gives 4 = 4 and zero values give the stated identity.",
        "dependencies":"Only the pinned independent Mathlib ring operations and ring normalization tactic are used.",
        "correspondence":{"reviewer":"synthetic-fixture-audit","source_statement":"For all integers a and b, (a+b)^2 = a^2 + 2ab + b^2.","definitions":"Integer addition, multiplication and natural square powers have their ordinary meanings.","hypotheses":"The variables range over all integers; no further premise is introduced.","conclusion":"The square of the sum equals the two squares and twice the product.","correspondence":"The exact closed Lean proposition includes both quantifiers and every term and coefficient of the source identity.","scope":"Synthetic engineering test of a classical identity, with no mathematical novelty or credit."}});
    let mut registry = json(&repo.join("lean/targets.json")).unwrap();
    let reading = v!({"en":{"title":"Non-credit binomial smoke","statement":"For all integers a and b, (a+b)^2 = a^2 + 2ab + b^2.","value":"Tests exact proposition, source binding and kernel checks; no research contribution."},"zh":{"title":"无贡献积分的二项式冒烟样例","statement":"对所有整数 a、b，(a+b)^2 = a^2 + 2ab + b^2。","value":"验证精确命题、原文绑定与内核检查的接口，不构成研究贡献。"}});
    let mut proposal = v!({"schema":"mathesis.paper-target-proposal.v1","repository":REPO,"target_id":ID,"source_digest":source_binding["sha256"],"source":source_binding,"kind":"written-result","producer_operation":"synthetic-fixture-author","target":{"state":"preparing","lean":lean,"target_digest":hash(lean.as_bytes())},"environment":registry["environment"],"sources":{"source.md":{"sha256":hash(source.as_bytes())}},"clauses":[{"id":"whole","source":"source.md","excerpt":source,"lean_fragment":"∀ a b : ℤ, (a + b) ^ 2 = a ^ 2 + 2 * a * b + b ^ 2"}],"review_scope":scope});
    for locale in ["en", "zh"] {
        proposal["reading"][locale]["title"] = reading[locale]["title"].clone();
        for field in ["statement", "motivation", "credit", "contribution"] {
            proposal["reading"][locale][field] = v!(source);
        }
    }
    // Core preparation::packed preserves the Value map order and one newline.
    let packed = |v: &Value| format!("{}\n", serde_json::to_string_pretty(v).unwrap());
    let proposal_bytes = packed(&sorted(&proposal));
    let mut audit = v!({"schema":"mathesis.paper-target-audit.v1","repository":REPO,"target_id":ID,"source_digest":hash(source.as_bytes()),"proposal_digest":hash(proposal_bytes.as_bytes()),"reviewer_operation":"synthetic-fixture-audit","disposition":"supported","omitted_source_clauses":[],"source_completeness_argument":source.repeat(2),"clauses":[{"clause":"whole","verdict":"matches"}]});
    for field in [
        "quantifiers",
        "definitions",
        "hypotheses",
        "conclusion",
        "boundary_cases",
        "nonvacuity",
        "dependencies",
        "scope_and_credit",
    ] {
        audit["clauses"][0][field] = v!(source);
    }
    let audit_bytes = packed(&sorted(&audit));
    let mut review = scope;
    review["evidence"] = v!({"proposal_sha256":hash(proposal_bytes.as_bytes()),"audit_sha256":hash(audit_bytes.as_bytes()),"owner_pull_request":3});
    registry["primary"] = v!(ID);
    registry["targets"][ID] = v!({"kind":"written-result","state":"ready","source":source_binding,"target_digest":hash(lean.as_bytes()),"reading":reading,"review":review});
    write_json(&repo.join("lean/targets.json"), &registry).unwrap();
    write(
        &repo.join(format!("lean/preparation/{ID}/proposal.json")),
        proposal_bytes,
    )
    .unwrap();
    write(
        &repo.join(format!("lean/preparation/{ID}/audit.json")),
        audit_bytes,
    )
    .unwrap();
    write(&repo.join(format!("lean/targets/{ID}/Target.lean")), lean).unwrap();
    let base = commit(repo);
    (root, base)
}
fn plan(checker: &Path, repo: &Path, base: &str, output: &Path) -> Output {
    let head = git(repo, &["rev-parse", "HEAD"]);
    let event = v!({"number":7,"repository":{"full_name":REPO,"default_branch":"main"},"pull_request":{"number":7,"base":{"ref":"main","sha":base,"repo":{"full_name":REPO}},"head":{"sha":head},"user":{"login":"fixture-contributor","id":42}}});
    let event_path = output.with_extension("event.json");
    write_json(&event_path, &event).unwrap();
    let lock = harness::lock(&layer()).unwrap();
    Command::new(checker)
        .arg("paper-plan")
        .arg(repo)
        .arg(event_path)
        .arg(string(&lock["core"]["revision"]).unwrap())
        .arg(output)
        .output()
        .unwrap()
}

fn preflight(checker: &Path, request: &Value) -> Output {
    let mut child = Command::new(checker)
        .arg("preparation-check")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(request).unwrap())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn real_core_shared_preflight_preserves_source_and_admission_boundaries() {
    let Some(checker) = checker() else {
        return;
    };
    for profile in ["mathlib", "trureturing"] {
        let (root, _) = fixture_profile(&checker, profile);
        let before = snapshot(root.path());
        let mut registry = json(&root.path().join("lean/targets.json")).unwrap();
        registry["primary"] = Value::Null;
        registry["targets"] = v!({});
        let registry_request = v!({"schema":"mathesis.preparation-check.v1",
            "action":"paper-registry","registry":registry});
        let validated: Value =
            serde_json::from_str(&ok(preflight(&checker, &registry_request))).unwrap();
        assert_eq!(validated, v!({"validated":true}));
        let mut invalid = registry_request.clone();
        invalid["registry"]["unknown_policy"] = v!(true);
        assert!(!preflight(&checker, &invalid).status.success());

        let proposal = json(
            &root
                .path()
                .join(format!("lean/preparation/{ID}/proposal.json")),
        )
        .unwrap();
        let audit = json(
            &root
                .path()
                .join(format!("lean/preparation/{ID}/audit.json")),
        )
        .unwrap();
        let request = v!({"schema":"mathesis.preparation-check.v1",
            "action":"paper-validate","registry":registry,"target_id":ID,
            "proposal":proposal,"audit":audit,"source":demo("Source.md")});
        let candidate: Value = serde_json::from_str(&ok(preflight(&checker, &request))).unwrap();
        assert_eq!(candidate["admitted"], false);
        assert_eq!(candidate["proof_credit"], false);
        assert_eq!(
            candidate["registry"]["targets"][ID]["target_digest"],
            hash(demo("Target.lean").as_bytes())
        );
        assert!(candidate["registry"]["targets"][ID]["review"]["evidence"].is_null());
        for field in ["source", "audit", "proposal"] {
            let mut invalid = request.clone();
            match field {
                "source" => invalid["source"] = v!("Changed original source"),
                "audit" => invalid["audit"]["clauses"][0]["verdict"] = v!("gap"),
                _ => invalid["proposal"]["target"]["lean"] = v!(demo("TamperedTarget.lean")),
            }
            assert!(
                !preflight(&checker, &invalid).status.success(),
                "{profile}: changed {field} must fail the existing core validator"
            );
        }
        assert_eq!(snapshot(root.path()), before);
    }
}

#[test]
fn real_core_plans_exact_demo_and_rejects_proof_with_target_tampering() {
    let Some(checker) = checker() else {
        return;
    };
    let (root, base) = fixture(&checker);
    let registry_bytes = fs::read(root.path().join("lean/targets.json")).unwrap();
    harness::install_with(
        &layer(),
        root.path(),
        &checker,
        REPO,
        "main",
        "mathlib",
        false,
    )
    .unwrap();
    assert_eq!(
        fs::read(root.path().join("lean/targets.json")).unwrap(),
        registry_bytes
    );
    let (_scratch, output) = output_directory("target-and-proof-tamper");
    write(
        &root.path().join(format!("lean/proofs/{ID}/Solution.lean")),
        demo("Solution.lean"),
    )
    .unwrap();
    commit(root.path());
    let plan_path = output.join("plan.json");
    let planned = plan(&checker, root.path(), &base, &plan_path);
    record_command(&output, "paper-plan", &planned);
    ok(planned);
    let exact = json(&plan_path).unwrap();
    assert_eq!(exact["maintenance"], false);
    assert_eq!(
        exact["shards"][0]["verification"]["target"],
        demo("Target.lean")
    );
    assert_eq!(
        exact["shards"][0]["verification"]["solution"],
        demo("Solution.lean")
    );
    // The Linux acceptance workflow builds the unchanged core Dockerfile from
    // this actual generated fixture, through the core's foundation exporter.
    if let Some(foundation) = std::env::var_os("MATHESIS_TEST_HARNESS_FOUNDATION") {
        let foundation = PathBuf::from(foundation);
        let exported = Command::new(&checker)
            .arg("paper-foundation")
            .arg(root.path())
            .arg(&base)
            .arg(&foundation)
            .output()
            .unwrap();
        record_command(&output, "paper-foundation", &exported);
        ok(exported);
        for name in ["lean-toolchain", "lakefile.toml", "lake-manifest.json"] {
            assert_eq!(
                fs::read(foundation.join("environment").join(name)).unwrap(),
                fs::read(
                    harness::assets(&layer())
                        .join("profiles/mathlib")
                        .join(name)
                )
                .unwrap()
            );
        }
        assert!(!foundation.join("mathlib").exists());
    }
    write(
        &root.path().join(format!("lean/targets/{ID}/Target.lean")),
        demo("TamperedTarget.lean"),
    )
    .unwrap();
    commit(root.path());
    preserve_fixture(root.path(), &output);
    let rejected = plan(&checker, root.path(), &base, &output.join("tampered.json"));
    record_command(&output, "tampered-paper-plan", &rejected);
    assert!(
        !rejected.status.success(),
        "target + proof edit must not receive a proof plan"
    );
    let reason = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        reason.contains("proof changes are outside the allowed project"),
        "{reason}"
    );
    assert!(!output.join("tampered.json").exists());
}

#[test]
fn real_core_target_maintenance_is_not_a_proof_and_stale_digest_cannot_elaborate() {
    let Some(checker) = checker() else {
        return;
    };
    let (root, base) = fixture(&checker);
    write(
        &root.path().join(format!("lean/targets/{ID}/Target.lean")),
        demo("TamperedTarget.lean"),
    )
    .unwrap();
    let head = commit(root.path());
    let scratch = tempfile::tempdir().unwrap();
    let output = scratch.path().join("maintenance.json");
    ok(plan(&checker, root.path(), &base, &output));
    let maintenance = json(&output).unwrap();
    assert_eq!(maintenance["maintenance"], true);
    assert_eq!(maintenance["shards"], v!([]));
    let extraction = Command::new(&checker)
        .arg("paper-targets")
        .arg(root.path())
        .arg(head)
        .arg(scratch.path().join("targets"))
        .output()
        .unwrap();
    assert!(
        !extraction.status.success(),
        "maintenance still must bind its exact recorded proposition"
    );
    let reason = String::from_utf8_lossy(&extraction.stderr);
    assert!(
        reason.contains("Lean target differs from its recorded digest"),
        "{reason}"
    );
}

#[test]
fn real_core_prepares_editable_helpers_and_plans_optional_library_imports() {
    let Some(checker) = checker() else {
        return;
    };
    for profile in ["mathlib", "trureturing"] {
        let (root, base) = fixture_profile(&checker, profile);
        let prepare = || {
            Command::new(&checker)
                .args(["paper-prepare"])
                .arg(root.path())
                .arg(ID)
                .output()
                .unwrap()
        };
        ok(prepare());
        let helper = root
            .path()
            .join(format!("lean/proofs/{ID}/Modules/Helpers/Bounds.lean"));
        let module = if profile == "trureturing" {
            fs::read_to_string(root.path().join("lean/environment/library-module.txt")).unwrap()
        } else {
            "Mathlib\n".into()
        };
        let helper_text = format!("import {}\n", module.trim());
        write(&helper, &helper_text).unwrap();
        let solution = format!("import Helpers.Bounds\n{}", demo("Solution.lean"));
        let proof = root.path().join(format!("lean/proofs/{ID}/Solution.lean"));
        write(&proof, &solution).unwrap();
        ok(prepare());
        let workspace = root.path().join(format!("lean/.proof-work/{ID}"));
        for name in ["README.md", "PROPOSITION.md", "PROOF_SUBMISSION.md"] {
            assert_eq!(
                fs::read(workspace.join(name)).unwrap(),
                fs::read(harness::assets(&layer()).join("guides").join(name)).unwrap()
            );
        }
        let notes = workspace.join("PROPOSITION.md");
        write(&notes, "Contributor's own source notes\n").unwrap();
        ok(prepare());
        assert_eq!(
            fs::read_to_string(&notes).unwrap(),
            "Contributor's own source notes\n"
        );
        assert_eq!(
            workspace.join("Solution.lean").canonicalize().unwrap(),
            proof.canonicalize().unwrap()
        );
        assert_eq!(
            workspace
                .join("Helpers/Bounds.lean")
                .canonicalize()
                .unwrap(),
            helper.canonicalize().unwrap()
        );
        assert_eq!(fs::read_to_string(&proof).unwrap(), solution);
        assert_eq!(fs::read_to_string(&helper).unwrap(), helper_text);
        commit(root.path());
        let output = tempfile::tempdir().unwrap();
        let plan_path = output.path().join("plan.json");
        ok(plan(&checker, root.path(), &base, &plan_path));
        let actual = json(&plan_path).unwrap();
        assert_eq!(actual["maintenance"], false);
        assert_eq!(
            actual["shards"][0]["verification"]["modules"]["Helpers.Bounds"],
            helper_text
        );
        assert_eq!(actual["shards"][0]["verification"]["solution"], solution);
        assert_eq!(
            actual["shards"][0]["environment"]["libraries"].is_array(),
            profile == "trureturing"
        );
    }
}

#[test]
#[ignore = "requires caller-owned prepared Linux Lean/Comparator/NanoDa slot; no downloads or unsandboxed fallback"]
fn demo_kernel_accepts_exact_proof_and_rejects_wrong_statement() {
    let checker = checker().expect("MATHESIS_TEST_PAPER_HARNESS is required");
    let workspace = PathBuf::from(
        std::env::var_os("MATHESIS_TEST_LEAN_WORKSPACE").expect("prepared core workspace required"),
    );
    for (name, accepted) in [("Solution.lean", true), ("WrongSolution.lean", false)] {
        let (root, base) = fixture(&checker);
        write(
            &root.path().join(format!("lean/proofs/{ID}/Solution.lean")),
            demo(name),
        )
        .unwrap();
        commit(root.path());
        let (_scratch, output) =
            output_directory(if accepted { "exact" } else { "wrong-statement" });
        preserve_fixture(root.path(), &output);
        let plan_path = output.join("plan.json");
        let planned = plan(&checker, root.path(), &base, &plan_path);
        record_command(&output, "paper-plan", &planned);
        ok(planned);
        let exact = json(&plan_path).unwrap();
        assert_eq!(exact["maintenance"], false);
        assert_eq!(exact["shards"].as_array().unwrap().len(), 1);
        assert_eq!(
            exact["shards"][0]["verification"]["target"],
            demo("Target.lean")
        );
        assert_eq!(exact["shards"][0]["verification"]["solution"], demo(name));
        let receipt_path = output.join("receipt.json");
        let verification = Command::new(&checker)
            .arg("paper-verify")
            .arg(&plan_path)
            .arg(&workspace)
            .arg(&receipt_path)
            .output()
            .unwrap();
        record_command(&output, "paper-verify", &verification);
        let receipt = json(&receipt_path).unwrap();
        assert_eq!(
            verification.status.success(),
            accepted,
            "{}{}",
            String::from_utf8_lossy(&verification.stdout),
            String::from_utf8_lossy(&verification.stderr)
        );
        assert_eq!(
            receipt["receipt"]["verdict"],
            if accepted { "proved" } else { "rejected" }
        );
        let aggregate = Command::new(&checker)
            .arg("paper-aggregate")
            .arg(&plan_path)
            .arg(&receipt_path)
            .output()
            .unwrap();
        record_command(&output, "paper-aggregate", &aggregate);
        if accepted {
            let comparison = &receipt["comparison"];
            assert_eq!(comparison["backend"], "lean-lake-comparator.v1");
            for flag in ["sandboxed", "lean_kernel", "nanoda"] {
                assert_eq!(comparison[flag], true, "missing {flag} acceptance");
            }
            assert_eq!(
                comparison["target_digest"],
                exact["shards"][0]["verification"]["target_digest"]
            );
            let report = fs::read_to_string(output.join("kernel.log")).unwrap();
            assert_eq!(comparison["report_digest"], hash(report.as_bytes()));
            for message in [
                "Your solution is okay!",
                "nanoda kernel accepts the solution",
                "Lean default kernel accepts the solution",
            ] {
                assert!(
                    report.contains(message),
                    "missing original kernel evidence: {message}"
                );
            }
            assert_eq!(ok(aggregate).trim(), "proved");
        } else {
            assert!(receipt["comparison"].is_null());
            let reason = receipt["receipt"]["reason"].as_str().unwrap();
            // Exact diagnostic from the pinned Lean v4.35.0 Comparator,
            // src/lake/Lake/Check/Compare.lean. A generic tool failure cannot pass.
            assert!(
                reason.starts_with("Comparator did not accept this proof:"),
                "{reason}"
            );
            assert!(
                reason.contains(
                    "Challenge and solution theorem statement do not match: 'wishpool_solution'"
                ),
                "{reason}"
            );
            assert!(
                !aggregate.status.success(),
                "wrong statement must not aggregate"
            );
            assert!(String::from_utf8_lossy(&aggregate.stderr)
                .contains("missing, stale or mismatched paper proof receipt"));
        }
    }
}
