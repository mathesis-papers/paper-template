mod support;
use mathesis_layer::{book, paper, util::*};
use serde_json::json as v;
use std::{fs, process::Command};
use support::*;
#[test]
fn pandoc_mapping_uses_ast_and_ignores_code_comments() {
    let text = r#"# Fixture

<!-- ::: {.remark #hidden mathesis="no"} -->

```text
::: {.theorem #code mathesis="no"}
```

::: {.remark #fixture mathesis="collected:adapter-fixture:1:fixture"}
Structural fixture, no mathematical assertion.
:::
"#;
    let envs = book::environments(&book::parse_markdown(text).unwrap()).unwrap();
    assert_eq!(envs.len(), 1);
    assert_eq!(envs[0].id, "fixture");
}
#[test]
fn external_tbook_migration_abi_invokes_installed_native_policy() {
    let t = fixture();
    let root = t.path();
    let script = r#"import sys
from pathlib import Path
from tbook import template
root, layer = map(Path, sys.argv[1:3])
found = template.find_migrations(layer / 'migrations', '0.7.6', '0.8.0')
assert [m.name for m in found] == ['v0.8.0.py']
notes = template.run_migration(found[0], root)
assert notes and any('native' in n.lower() for n in notes)
"#;
    command_ok(
        Command::new("python3")
            .args(["-c", script])
            .arg(root)
            .arg(assets())
            .env("PYTHONPATH", source_root().join("tools"))
            .env("MATHESIS_LAYER_BIN", env!("CARGO_BIN_EXE_mathesis-layer"))
            .env("MATHESIS_LAYER_NO_BUILD", "1")
            .output()
            .unwrap(),
    );
    assert_eq!(
        paper::config(&root.join("site.toml")).unwrap()["site"]["post_build"],
        layer().hook().unwrap()
    );
}
#[test]
fn real_upstream_checks_both_editions_and_native_claim_mapping() {
    let t = fixture();
    let root = t.path();
    install_external_engine(root);
    // External fixture only: prose has no theorem and carries no Lean receipt.
    let mut mapping = json(&root.join(".mathesis/book.json")).unwrap();
    mapping["pending_claims"] = v!([]);
    mapping["results"] = v!({"fixture":{"claim":"collected:adapter-fixture:1:fixture","gids":[],"comparison_verdict":"none","compared_public_gid":null,"comparison_commit":"a".repeat(40)}});
    save(root, ".mathesis/book.json", &mapping);
    save(
        root,
        ".mathesis/review.json",
        &v!({"results":{"fixture":{"comparison_verdict":"none","compared_public_gid":null,"comparison_commit":"a".repeat(40),"scope":"Structural fixture with no assertion or proof."}}}),
    );
    // tbook's lock is an external published contract, not a new Lean install.
    fs::copy(
        source_root().join("trureturing.lock.json"),
        root.join("trureturing.lock.json"),
    )
    .unwrap();
    for lang in ["zh", "en"] {
        put(root,&format!("books/adapter-fixture/{lang}/README.md"),"# Structural fixture\n\n::: {.remark #fixture mathesis=\"collected:adapter-fixture:1:fixture\"}\nStructural software fixture with no mathematical assertion.\n:::\n");
    }
    paper::front(root).unwrap();
    // Machinery imported from the installed manifests and exact source files.
    command_ok(cli(root, &["check"]));
    let page = root.join("books/adapter-fixture/en/README.md");
    let text = fs::read_to_string(&page).unwrap();
    fs::write(
        &page,
        text.replace(" mathesis=\"collected:adapter-fixture:1:fixture\"", ""),
    )
    .unwrap();
    let result = cli(root, &["check"]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("result ids differ"));
}
#[test]
fn real_catalog_projection_fill_and_zenodo_preserve_original_bytes_when_supplied() {
    let Some(source) = std::env::var_os("MATHESIS_TEST_PAPER") else {
        eprintln!("real catalog replay requires caller-supplied MATHESIS_TEST_PAPER");
        return;
    };
    let source = std::path::PathBuf::from(source);
    let p = paper::projection(&layer(), &source).unwrap();
    let dest = tempfile::tempdir().unwrap();
    let root = dest.path();
    install_external_engine(root);
    // Fill starts from an unselected, empty template using the actual source pin.
    put(
        root,
        ".gitignore",
        fs::read(source_root().join(".gitignore")).unwrap(),
    );
    put(root, "PROJECT.md", "# Test consumer\n");
    let work = &p.paper["work"];
    let args = paper::Fill {
        source: &source,
        slug: work["work"].as_str().unwrap(),
        title_zh: work["title"].as_str().unwrap(),
        title_en: work["title"].as_str().unwrap(),
        repository: &format!(
            "mathesis-papers/{}",
            work["repository_name"].as_str().unwrap()
        ),
        short_slug_reason: None,
    };
    paper::fill(&layer(), root, args).unwrap();
    fs::copy(
        source_root().join("trureturing.lock.json"),
        root.join("trureturing.lock.json"),
    )
    .unwrap();
    // A newly imported skeleton must satisfy the actual external book contract.
    command_ok(tbook(root, &["check", "--offline"]).unwrap());
    for name in strings(&p.manifest["generated_paths"]).unwrap() {
        assert_eq!(
            paper::catalog_bytes(root, &name).unwrap(),
            paper::catalog_bytes(&source, &name).unwrap()
        );
    }
    assert!(paper::check(&layer(), root, true).is_err());
    let output = dest.path().join("build/payload-fixture");
    paper::zenodo_payload(root, &output, &format!("v{}", work["current_version"]), &p).unwrap();
    let files = json(&output.join("files.json")).unwrap();
    for file in files["files"].as_array().unwrap() {
        let path = file["path"].as_str().unwrap();
        assert_eq!(file["sha256"], digest(&output.join(path)).unwrap());
    }
}

#[test]
fn real_upstream_written_proof_checks_are_not_replaced_by_mapping_checks() {
    let t = fixture();
    let root = t.path();
    install_external_engine(root);
    fs::copy(
        source_root().join("trureturing.lock.json"),
        root.join("trureturing.lock.json"),
    )
    .unwrap();
    let request = "https://github.com/the-omega-institute/trureturing-requests/issues/1";
    let mut mapping = json(&root.join(".mathesis/book.json")).unwrap();
    mapping["pending_claims"] = v!([]);
    mapping["results"] = v!({"fixture":{"claim":"collected:adapter-fixture:1:fixture","gids":[],"comparison_verdict":"none","compared_public_gid":null,"comparison_commit":"a".repeat(40),"formalization_request":{"url":request,"label":"Structural integration fixture"}}});
    save(root, ".mathesis/book.json", &mapping);
    save(
        root,
        ".mathesis/review.json",
        &v!({"results":{"fixture":{"comparison_verdict":"none","compared_public_gid":null,"comparison_commit":"a".repeat(40),"scope":"Software fixture, not a mathematical result or admission."}}}),
    );
    let text=format!("# Structural fixture\n\n::: {{.theorem #fixture status=\"written-proof\" proof=\"pf-fixture\" mathesis=\"collected:adapter-fixture:1:fixture\" doi=\"10.1000/integration.fixture\" source=\"Integration fixture\" request=\"{request}\"}}\nStructural fixture with no mathematical claim.\n:::\n\n::: {{.proof #pf-fixture}}\nStructural argument text, no mathematical assertion.\n:::\n");
    for lang in ["zh", "en"] {
        put(
            root,
            &format!("books/adapter-fixture/{lang}/README.md"),
            &text,
        );
    }
    paper::front(root).unwrap();
    command_ok(cli(root, &["check"]));
    // Fully valid digest data still cannot waive the external evidence policy.
    let page = root.join("books/adapter-fixture/en/README.md");
    fs::write(
        &page,
        text.replace("Structural argument text, no mathematical assertion.", ""),
    )
    .unwrap();
    let output = cli(root, &["check"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("is empty"));
    fs::write(&page, &text).unwrap();
    mapping["results"]["fixture"]["formalization_request"]["url"] =
        v!("https://github.com/the-omega-institute/trureturing-requests/issues/2");
    save(root, ".mathesis/book.json", &mapping);
    paper::front(root).unwrap();
    let output = cli(root, &["check"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("written-proof request differ"));
}

#[test]
fn ordinary_layer_update_runs_native_migration_and_preserves_paper_bytes() {
    let t = fixture();
    let root = t.path();
    install_external_engine(root);
    let cfg = root.join("template.d/mathesis.toml");
    let text = fs::read_to_string(&cfg).unwrap();
    fs::write(
        &cfg,
        text.replace("version = \"0.8.0\"", "version = \"0.7.6\""),
    )
    .unwrap();
    let mut base = json(&root.join("template.d/mathesis.manifest.json")).unwrap();
    base["version"] = v!("0.7.6");
    save(root, "template.d/mathesis.manifest.json", &base);
    let legacy: serde_json::Value =
        serde_json::from_str(include_str!("../legacy-site-hooks.json")).unwrap();
    let site = root.join("site.toml");
    let text = fs::read_to_string(&site).unwrap();
    let current = serde_json::to_string(&layer().hook().unwrap()).unwrap();
    fs::write(
        &site,
        text.replace(&current, &serde_json::to_string(&legacy[0]).unwrap()),
    )
    .unwrap();
    let frozen = json(&root.join(".mathesis/generated.json")).unwrap();
    let original: std::collections::BTreeMap<_, _> = strings(&frozen["generated_paths"])
        .unwrap()
        .iter()
        .map(|name| (name.clone(), paper::catalog_bytes(root, name).unwrap()))
        .collect();
    let source = tempfile::tempdir().unwrap();
    copy_tree(&assets(), &source.path().join("docs/layer-mathesis"));
    copy_tree(
        &source_root().join("template.d"),
        &source.path().join("template.d"),
    );
    for name in [
        "layer-mathesis-paper-book",
        "layer-mathesis-paper-sync",
        "layer-mathesis-paper-media",
    ] {
        copy_tree(
            &source_root().join("skills").join(name),
            &source.path().join("skills").join(name),
        );
    }
    for name in ["layer-mathesis-check.yml", "layer-mathesis-zenodo.yml"] {
        put(
            source.path(),
            &format!(".github/workflows/{name}"),
            fs::read(source_root().join(".github/workflows").join(name)).unwrap(),
        );
    }
    // Even when present at the donor, examples are outside layer ownership.
    put(
        source.path(),
        "books/example-monograph/book.toml",
        "not an owned layer file",
    );
    let result = Command::new(env!("CARGO_BIN_EXE_mathesis-layer"))
        .arg("--root")
        .arg(root)
        .arg("--layer-assets")
        .arg(assets())
        .args(["update-layer", "--source"])
        .arg(source.path())
        .env("MATHESIS_LAYER_BIN", env!("CARGO_BIN_EXE_mathesis-layer"))
        .env("MATHESIS_LAYER_NO_BUILD", "1")
        .output()
        .unwrap();
    command_ok(result);
    assert_eq!(
        paper::config(&root.join("template.d/mathesis.toml")).unwrap()["template"]["version"],
        "0.8.0"
    );
    assert_eq!(
        paper::config(&site).unwrap()["site"]["post_build"],
        layer().hook().unwrap()
    );
    assert!(!root.join("books/example-monograph").exists());
    for (name, bytes) in original {
        assert_eq!(paper::catalog_bytes(root, &name).unwrap(), bytes);
    }
}

#[test]
fn upstream_template_update_does_not_restore_an_unowned_example() {
    let t = fixture();
    let root = t.path();
    let source = tempfile::tempdir().unwrap();
    put(
        source.path(),
        "template.toml",
        fs::read_to_string(root.join("template.toml"))
            .unwrap()
            .replace("0.8.2", "0.8.3"),
    );
    copy_tree(&root.join("tools"), &source.path().join("tools"));
    copy_tree(&root.join("docs"), &source.path().join("docs"));
    put(
        source.path(),
        ".gitignore",
        fs::read(root.join(".gitignore")).unwrap(),
    );
    put(
        source.path(),
        "books/example-monograph/book.toml",
        "upstream example fixture\n",
    );
    let script = r#"import sys
from pathlib import Path
from tbook import template
root, source = map(Path, sys.argv[1:3])
for path in (root, source):
    cfg = template.TemplateConfig.load(path)
    (path / 'template-manifest.json').write_text(template.build_manifest(path, cfg).to_json())
result = template.update(root, layer=None, source=str(source))
assert not result.errors, result.errors
assert not (root / 'books/example-monograph').exists()
assert (root / 'books/adapter-fixture/en/README.md').is_file()
"#;
    command_ok(
        Command::new("python3")
            .args(["-c", script])
            .arg(root)
            .arg(source.path())
            .env("PYTHONPATH", source_root().join("tools"))
            .output()
            .unwrap(),
    );
}
