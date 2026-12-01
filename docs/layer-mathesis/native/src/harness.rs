//! Workspace installation only. Mathematical admission, planning, kernels and
//! publication are delegated to the pinned existing core harness.
use crate::{layout::Layer, util::*};
use serde_json::{json as value, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub fn assets(layer: &Layer) -> PathBuf {
    layer.assets.join("harness")
}

pub fn lock(layer: &Layer) -> Result<Value> {
    let base = assets(layer);
    let lock = json(&base.join("harness.lock.json"))?;
    require(
        lock["schema"] == "mathesis.paper-harness-assets.v1",
        "unknown harness asset contract",
    )?;
    require(
        matches(r"^[a-f0-9]{40}$", string(&lock["core"]["revision"])?),
        "invalid core pin",
    )?;
    for (name, expected) in object(&lock["files"])? {
        require(
            digest(&safe(&base, name)?)? == string(expected)?,
            format!("harness asset differs: {name}"),
        )?;
    }
    Ok(lock)
}

/// A supplied checkout is a tools checkout, never the candidate paper tree.
/// Builds use the existing core package and Cargo.lock, without a local Lean build.
pub fn binary(
    layer: &Layer,
    root: &Path,
    source: Option<&Path>,
    supplied_binary: Option<&Path>,
) -> Result<PathBuf> {
    let lock = lock(layer)?;
    let core = &lock["core"];
    let revision = string(&core["revision"])?;
    let cache = safe(root, &format!(".cache/mathesis-paper-harness/{revision}"))?;
    require(
        supplied_binary.is_none() || source.is_some(),
        "a prebuilt checker requires its exact clean --checker-source checkout",
    )?;
    let source = if let Some(source) = source {
        let source = source.canonicalize()?;
        require(
            !source.starts_with(root),
            "checker source must be outside the paper repository",
        )?;
        let observed = run(Command::new("git")
            .arg("-C")
            .arg(&source)
            .args(["rev-parse", "HEAD"]))?;
        require(
            String::from_utf8_lossy(&observed.stdout).trim() == revision,
            "checker checkout differs from the pinned core revision",
        )?;
        let status = run(Command::new("git").arg("-C").arg(&source).args([
            "status",
            "--porcelain",
            "--untracked-files=normal",
        ]))?;
        require(
            status.stdout.is_empty(),
            "checker checkout has local changes; use an exact clean tools checkout",
        )?;
        source
    } else {
        fs::create_dir_all(&cache)?;
        let source = cache.join("source");
        if !source.exists() {
            let scratch = tempfile::tempdir_in(&cache)?;
            let archive = scratch.path().join("source.tar.gz");
            run(Command::new("curl")
                .args([
                    "--proto",
                    "=https",
                    "--tlsv1.2",
                    "-fsSL",
                    "--retry",
                    "3",
                    "--max-time",
                    "180",
                ])
                .arg(string(&core["source_archive"])?)
                .arg("-o")
                .arg(&archive))?;
            require(
                digest(&archive)? == string(&core["source_archive_sha256"])?,
                "core source archive checksum mismatch",
            )?;
            let staged = scratch.path().join("source");
            fs::create_dir(&staged)?;
            run(Command::new("tar")
                .arg("-xzf")
                .arg(&archive)
                .arg("-C")
                .arg(&staged)
                .arg("--strip-components=1"))?;
            fs::rename(staged, &source)?;
        }
        source
    };
    if let Some(binary) = supplied_binary {
        let binary = binary.canonicalize()?;
        require(
            !binary.starts_with(root) && binary.is_file(),
            "prebuilt checker must be an ordinary tools file outside the paper repository",
        )?;
        return Ok(binary);
    }
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| cache.join("target"));
    let target = if target.is_absolute() {
        target
    } else {
        std::env::current_dir()?.join(target)
    };
    let toolchain = string(&core["rust_toolchain"])?;
    let installed = run(Command::new("rustup").args(["toolchain", "list"]))?;
    if !String::from_utf8_lossy(&installed.stdout)
        .lines()
        .any(|line| {
            line.split_whitespace()
                .next()
                .is_some_and(|name| name == toolchain || name.starts_with(&format!("{toolchain}-")))
        })
    {
        run(Command::new("rustup").args([
            "toolchain",
            "install",
            toolchain,
            "--profile",
            "minimal",
        ]))?;
    }
    run(Command::new("cargo")
        .arg(format!("+{toolchain}"))
        .args([
            "build",
            "--locked",
            "--release",
            "--jobs",
            "1",
            "--manifest-path",
        ])
        .arg(source.join("sdk/proof-harness/Cargo.toml"))
        .arg("--target-dir")
        .arg(&target))?;
    Ok(target.join("release/mathesis-proof-harness"))
}

pub fn install_with(
    layer: &Layer,
    root: &Path,
    binary: &Path,
    repository: &str,
    branch: &str,
    profile: &str,
    auto_merge: bool,
) -> Result<Value> {
    require(
        ["mathlib", "trureturing"].contains(&profile),
        "choose mathlib or trureturing",
    )?;
    let lock = lock(layer)?;
    let revision = string(&lock["core"]["revision"])?;
    // Render into scratch first. Conflicts are detected across the whole overlay
    // before any paper file is written. The core's exports remain byte-exact.
    let rendered = tempfile::tempdir()?;
    run(Command::new(binary)
        .arg("paper-init")
        .arg(rendered.path())
        .args([repository, branch, revision, profile]))?;
    let mut files = BTreeMap::new();
    for path in entries(rendered.path())? {
        if path.is_file() {
            let name = path
                .strip_prefix(rendered.path())
                .map_err(|e| invalid(e.to_string()))?
                .to_str()
                .ok_or_else(|| invalid("non-UTF8 export"))?
                .to_owned();
            files.insert(name, fs::read(path)?);
        }
    }
    // Check the real exported environment, workflows and guides against the
    // exact core assets. Authored paper files remain subject to conflict checks.
    for (name, expected) in object(&lock["files"])? {
        let destination = if let Some(name) = name.strip_prefix(&format!("profiles/{profile}/")) {
            Some(format!("lean/environment/{name}"))
        } else if let Some(name) = name.strip_prefix("guides/") {
            Some(format!("lean/{name}"))
        } else {
            name.strip_prefix("workflows/")
                .map(|n| format!(".github/workflows/{n}"))
        };
        if let Some(destination) = destination {
            let expected = if name.starts_with("workflows/") {
                fs::read_to_string(assets(layer).join(name))?
                    .replace("__HARNESS_REVISION__", revision)
                    .into_bytes()
            } else {
                let bytes = fs::read(assets(layer).join(name))?;
                require(
                    hash(&bytes) == string(expected)?,
                    "core asset snapshot differs",
                )?;
                bytes
            };
            require(
                files.get(&destination) == Some(&expected),
                format!("core export differs: {destination}"),
            )?;
        }
    }
    // A complete Lake project for immediate non-credit experimentation. It is
    // outside targets/proofs and never receives a production target identity.
    for path in entries(&assets(layer).join("demo"))? {
        if path.is_file() {
            let base = assets(layer).join("demo");
            let name = path
                .strip_prefix(base)
                .map_err(|e| invalid(e.to_string()))?
                .to_str()
                .ok_or_else(|| invalid("non-UTF8 demo asset"))?
                .to_owned();
            files.insert(format!("lean/demo/{name}"), fs::read(path)?);
        }
    }
    for path in entries(&assets(layer).join("engineering"))? {
        if path.is_file() {
            let base = assets(layer).join("engineering");
            let name = path
                .strip_prefix(base)
                .map_err(|e| invalid(e.to_string()))?
                .to_str()
                .ok_or_else(|| invalid("non-UTF8 engineering asset"))?
                .to_owned();
            let bytes = if name == ".chrono-harness/template-answers.yml" {
                fs::read_to_string(path)?
                    .replace("__PAPER_REPOSITORY__", repository)
                    .replace("dev_branch: main", &format!("dev_branch: {branch}"))
                    .into_bytes()
            } else {
                fs::read(path)?
            };
            files.insert(format!("lean/engineering/{name}"), bytes);
        }
    }
    let registry = "lean/targets.json";
    let existing_registry = safe(root, registry)?;
    if present(&existing_registry) {
        let existing = json(&existing_registry)?;
        let expected: Value = serde_json::from_slice(&files[registry])?;
        for field in [
            "schema",
            "repository",
            "branch",
            "harness_revision",
            "environment",
        ] {
            require(
                existing[field] == expected[field],
                format!("existing paper {field} differs; use owner maintenance"),
            )?;
        }
        require(
            existing["auto_merge"] == auto_merge,
            "existing auto_merge policy differs; use owner maintenance",
        )?;
        // Never replace admitted targets, proofs or their evidence on a rerun.
        files.remove(registry);
    } else {
        let mut initial: Value = serde_json::from_slice(&files[registry])?;
        initial["auto_merge"] = value!(auto_merge);
        files.insert(registry.into(), json_bytes(&initial)?);
    }
    for (name, bytes) in &files {
        let path = safe(root, name)?;
        require(
            !present(&path) || (path.is_file() && fs::read(path)? == *bytes),
            format!("preserving different existing {name}; use owner maintenance"),
        )?;
    }
    for (name, bytes) in &files {
        let path = safe(root, name)?;
        if !present(&path) {
            write(&path, bytes)?;
        }
    }
    Ok(
        value!({"schema":"mathesis.paper-setup.v1", "repository":repository,
        "harness_revision":revision,"profile":profile,"auto_merge":auto_merge,
        "stage":"workspace-installed","research_ready":false,
        "registry":"lean/targets.json","stages":"docs/layer-mathesis/harness/stages.json",
        "demo":{"path":"lean/demo","research":false,"credit":false},
        "next":"Owner source preparation, separate audit, pinned elaboration and protected admission"}),
    )
}

pub fn setup(
    layer: &Layer,
    root: &Path,
    source: Option<&Path>,
    supplied_binary: Option<&Path>,
    repository: &str,
    branch: &str,
    profile: &str,
    auto_merge: bool,
) -> Result<Value> {
    let checker = binary(layer, root, source, supplied_binary)?;
    install_with(
        layer, root, &checker, repository, branch, profile, auto_merge,
    )
}
