mod support;
use mathesis_layer::{book, paper, util::*};
use serde_json::json as v;
use std::{fs, process::Command};
use support::*;
#[test]
fn upstream_div_boundaries_interrupt_prose_math_and_preserve_nested_order() {
    let text = r#"Prose without a blank line.
::: {.remark #first mathesis="collected:fixture:1:first" title="First"}
Body without blank separation before its closing fence.
:::
::: {.remark #adjacent mathesis="collected:fixture:1:adjacent"}
Adjacent to the block whose opener raw Pandoc loses.
:::
$$
x = x
$$
:::: {.theorem #math lean="D5/S1/Test.result"}
Statement.
::: proof
Anonymous nested proof.
:::
::::

::: {.remark #blank}
Normal blank-separated control.
:::
"#;
    let envs = book::environments(&book::parse_markdown(text).unwrap()).unwrap();
    assert_eq!(
        envs.iter()
            .map(|e| (e.id.as_str(), e.kind.as_str()))
            .collect::<Vec<_>>(),
        [
            ("first", "remark"),
            ("adjacent", "remark"),
            ("math", "theorem"),
            ("", "proof"),
            ("blank", "remark")
        ]
    );
    assert_eq!(envs[0].attrs["mathesis"], "collected:fixture:1:first");
    assert_eq!(envs[0].attrs["title"], "First");
    assert_eq!(envs[2].lean, ["D5/S1/Test.result"]);
}

#[test]
fn boundary_compatibility_keeps_literal_fences_opaque() {
    let text = r#"# Literal examples

````text
::: {.remark #backtick mathesis="no"}
```
:::
````

~~~text
::: {.remark #tilde mathesis="no"}
`unmatched backtick inside fenced code
:::
~~~~

    ::: {.remark #indented mathesis="no"}
    :::

<!--
::: {.remark #comment mathesis="no"}
:::
`unmatched backtick inside a comment
-->

`::: {.remark #inline mathesis="no"}`

``Multiline inline code
::: {.remark #multiline mathesis="no"}
:::
ends here``

Prose followed by a real environment.
::: {.remark #real mathesis="collected:fixture:1:real"}
Only this environment is selected.
:::
"#;
    let envs = book::environments(&book::parse_markdown(text).unwrap()).unwrap();
    assert_eq!(envs.len(), 1);
    assert_eq!(envs[0].id, "real");
}

#[test]
fn boundary_compatibility_does_not_admit_malformed_or_unclosed_divs() {
    for text in [
        "Prose\n::: {.remark #bad title=\"unclosed}\nText\n:::\n",
        "Prose\n::: {.remark #bad}\nUnclosed block\n",
        "::: {.remark #outer}\n::: proof\nOnly one close\n:::\n",
    ] {
        assert!(book::parse_markdown(text).is_err(), "{text}");
    }
}

fn replay_book_parser_corpus(corpus: &serde_json::Value) {
    for row in corpus["books"].as_array().unwrap() {
        let mut parsed = std::collections::BTreeMap::new();
        for file in row["files"].as_array().unwrap() {
            let path = file["path"].as_str().unwrap();
            let text = file["text"].as_str().unwrap();
            assert_eq!(hash(text.as_bytes()), file["sha256"], "{path}");
            let ast = book::parse_markdown(text).unwrap();
            let envs = book::environments(&ast).unwrap();
            let actual: Vec<_> = envs
                .iter()
                .map(|e| v!({"id":e.id,"kind":e.kind,"attrs":e.attrs,"lean":e.lean}))
                .collect();
            assert_eq!(
                v!(actual),
                file["environments"],
                "{} @ {}: {path}",
                row["repository"],
                row["commit"]
            );
            parsed.insert(path, (ast, envs));
        }
        let slug = row["mapping"]["book"].as_str().unwrap();
        let mut shapes = vec![];
        for lang in ["zh", "en"] {
            let prefix = format!("books/{slug}/{lang}/");
            let summary = &parsed[format!("{prefix}SUMMARY.md").as_str()].0;
            let paths = book::chapter_paths(summary).unwrap();
            let mut envs = vec![];
            for path in &paths {
                envs.extend(parsed[format!("{prefix}{path}").as_str()].1.clone());
            }
            book::mapping_envs(&row["mapping"], &envs, lang).unwrap();
            shapes.push((
                paths,
                envs.iter()
                    .map(|e| (&e.id, &e.kind, &e.lean, e.attrs.get("mathesis")))
                    .map(|(id, kind, lean, claim)| {
                        (id.clone(), kind.clone(), lean.clone(), claim.cloned())
                    })
                    .collect::<Vec<_>>(),
            ));
        }
        assert_eq!(
            shapes[0], shapes[1],
            "{} edition sequence",
            row["repository"]
        );
    }
}

#[test]
fn exact_published_books_recover_original_environments_and_claim_mappings() {
    // Original bytes and expected environments from the admitted upstream scanner,
    // not edited translations or a replacement evidence/comparison policy.
    let corpus = serde_json::from_str(PUBLISHED_BOOK_PARSER_FIXTURE).unwrap();
    replay_book_parser_corpus(&corpus);
}

#[test]
fn caller_supplied_immutable_book_corpus_matches_upstream_sequences() {
    let Some(path) = std::env::var_os("MATHESIS_TEST_BOOK_CORPUS") else {
        eprintln!("whole-library replay requires caller-supplied MATHESIS_TEST_BOOK_CORPUS");
        return;
    };
    replay_book_parser_corpus(&json(std::path::Path::new(&path)).unwrap());
}

#[test]
fn recovered_environments_keep_mapping_failures_meaningful() {
    let corpus: serde_json::Value = serde_json::from_str(PUBLISHED_BOOK_PARSER_FIXTURE).unwrap();
    let row = &corpus["books"][0];
    let mut envs = vec![];
    for file in row["files"].as_array().unwrap() {
        if file["path"].as_str().unwrap().contains("/en/") {
            envs.extend(
                book::environments(&book::parse_markdown(file["text"].as_str().unwrap()).unwrap())
                    .unwrap(),
            );
        }
    }
    let mapping = &row["mapping"];
    book::mapping_envs(mapping, &envs, "en").unwrap();
    let selected = envs
        .iter()
        .position(|e| e.attrs.contains_key("mathesis"))
        .unwrap();
    let mut bad = envs.clone();
    bad.push(bad[selected].clone());
    assert!(book::mapping_envs(mapping, &bad, "en")
        .unwrap_err()
        .to_string()
        .contains("result ids differ"));
    let mut bad = envs.clone();
    bad.remove(selected);
    assert!(book::mapping_envs(mapping, &bad, "en").is_err());
    let mut bad = envs.clone();
    bad[selected].id = "extra-unmapped-result".into();
    assert!(book::mapping_envs(mapping, &bad, "en").is_err());
    let mut bad = envs.clone();
    bad[selected]
        .attrs
        .insert("mathesis".into(), "collected:wrong:1:s1".into());
    assert!(book::mapping_envs(mapping, &bad, "en")
        .unwrap_err()
        .to_string()
        .contains("claim/GIDs differ"));
    let mut bad = envs.clone();
    bad[selected].lean.push("D5/S1/Wrong.result".into());
    assert!(book::mapping_envs(mapping, &bad, "en").is_err());
    let mut bad = envs.clone();
    let written = bad
        .iter_mut()
        .find(|e| e.attrs.contains_key("request"))
        .unwrap();
    written.attrs.insert(
        "request".into(),
        "https://github.com/the-omega-institute/trureturing-requests/issues/999999999".into(),
    );
    assert!(book::mapping_envs(mapping, &bad, "en")
        .unwrap_err()
        .to_string()
        .contains("written-proof request differ"));
    let mut bad_mapping = mapping.clone();
    let same = mapping["results"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, row)| row["comparison_verdict"] == "same")
        .unwrap()
        .0;
    bad_mapping["results"][same]["compared_public_gid"] = v!("D5/S1/Unknown.result");
    assert!(book::mapping_envs(&bad_mapping, &envs, "en")
        .unwrap_err()
        .to_string()
        .contains("same requires a formal result citing that exact declaration"));
}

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
        put(root,&format!("books/adapter-fixture/{lang}/README.md"),"# Structural fixture\n\nLead prose without a separating blank line.\n::: {.remark #fixture mathesis=\"collected:adapter-fixture:1:fixture\"}\nStructural software fixture with no mathematical assertion.\n:::\n");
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
    for broken in [
        text.replace("#fixture", "#different-edition-id"),
        text.replace(".remark", ".example"),
        text.replace("#fixture", "#fixture #second-id"),
        text.replace(".remark", ".theorem lean=\"D5/S1/Unknown.result\""),
    ] {
        fs::write(&page, broken).unwrap();
        let result = cli(root, &["check"]);
        assert!(
            !result.status.success(),
            "invalid upstream grammar/evidence/parity passed"
        );
    }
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
        text.replace(
            concat!("version = \"", env!("CARGO_PKG_VERSION"), "\""),
            "version = \"0.7.6\"",
        ),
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
    let frozen_path = root.join(".mathesis/generated.json");
    let frozen_bytes = fs::read(&frozen_path).unwrap();
    let frozen = json(&frozen_path).unwrap();
    let owned = [
        ("lean/targets/sample/Target.lean", "-- target fixture\n"),
        ("lean/proofs/sample/Solution.lean", "-- proof fixture\n"),
        (
            "lean/proofs/sample/Modules/Helper.lean",
            "-- helper fixture\n",
        ),
        (
            ".github/workflows/paper-proof.yml",
            "name: Owned proof fixture\n",
        ),
        (
            ".github/workflows/paper-publish.yml",
            "name: Owned receipt fixture\n",
        ),
    ];
    for (name, bytes) in owned {
        put(root, name, bytes);
    }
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
    for name in [
        "layer-mathesis-check.yml",
        "layer-mathesis-kernel-acceptance.yml",
        "layer-mathesis-zenodo.yml",
    ] {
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
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(
        paper::config(&site).unwrap()["site"]["post_build"],
        layer().hook().unwrap()
    );
    assert!(!root.join("books/example-monograph").exists());
    for (name, bytes) in original {
        assert_eq!(paper::catalog_bytes(root, &name).unwrap(), bytes);
    }
    for (name, bytes) in owned {
        assert_eq!(fs::read(root.join(name)).unwrap(), bytes.as_bytes());
    }
    assert_eq!(fs::read(frozen_path).unwrap(), frozen_bytes);
}

#[test]
fn exported_paper_profile_fits_the_layer_without_rewriting_publisher_inputs() {
    let Some(harness) = std::env::var_os("MATHESIS_TEST_PAPER_HARNESS") else {
        eprintln!("paper proof export replay requires caller-supplied MATHESIS_TEST_PAPER_HARNESS");
        return;
    };
    let harness = std::path::PathBuf::from(harness).canonicalize().unwrap();
    let t = fixture();
    let root = t.path();
    install_external_engine(root);
    let before = snapshot(root);
    let revision = "a".repeat(40);
    let install = || {
        command_ok(
            Command::new(&harness)
                .current_dir(root)
                .args([
                    "paper-init",
                    ".",
                    "mathesis-papers/adapter-fixture",
                    "main",
                    &revision,
                    "mathlib",
                ])
                .output()
                .unwrap(),
        );
    };
    install();
    assert_eq!(errors(root), "");
    let registry = json(&root.join("lean/targets.json")).unwrap();
    assert_eq!(registry["harness_revision"], revision);
    assert_eq!(registry["targets"], v!({}));
    assert!(registry["primary"].is_null());

    put(
        root,
        "lean/proofs/sample/Solution.lean",
        "-- file fixture\n",
    );
    let installed = snapshot(root);
    install();
    assert_eq!(snapshot(root), installed);
    for (name, bytes) in before {
        assert_eq!(fs::read(root.join(name)).unwrap(), bytes);
    }
}

#[test]
fn upstream_template_update_preserves_owned_books_and_absent_examples() {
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
    put(
        source.path(),
        "books/example-primer/book.toml",
        "donor bytes\n",
    );
    put(
        root,
        "books/example-primer/book.toml",
        "local reference bytes\n",
    );
    let site = root.join("site.toml");
    let contents = fs::read_to_string(&site).unwrap();
    fs::write(site, contents.replace("hide=[]", "hide=['example-primer']")).unwrap();
    assert_eq!(errors(root), "");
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
    assert_eq!(
        fs::read(root.join("books/example-primer/book.toml")).unwrap(),
        b"local reference bytes\n"
    );
    assert_eq!(errors(root), "");
}

// Immutable source bytes, mapping records and scanner output for the two actual
// regressions. Kept in this existing test source so frozen-manifest validation
// does not require a new installed machinery path. The full library corpus can
// be supplied through MATHESIS_TEST_BOOK_CORPUS above.
const PUBLISHED_BOOK_PARSER_FIXTURE: &str = r####"{
  "schema": 1,
  "inventory_sha256": "8134ba47da14bed5a9f12a4ec2b062931cdaccc296cf22a831d961753015cc8c",
  "scanner_blob": "c2dc5eea11afa16c1e453e36cdf87bf54765b520",
  "books": [
    {
      "repository": "mathesis-papers/10.5281-zenodo.23884884",
      "commit": "54210cca6b91d9eae9ce5a67066e5eddaa3e4c05",
      "work": "denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance",
      "files": [
        {
          "path": "books/denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance/en/README.md",
          "blob": "994f07317c34ef921ad8dd2bf71c3da2dc1b9236",
          "sha256": "2b647be76d7824b8a0e5b981a067ed6277fc2ba2079f6863b108ca7d0ab89255",
          "text": "# Can symmetric noise make a state less directionless?\n\nImagine eight identical quantum two-level systems, called qubits. Instead of tracking which particular qubit is in state 1, consider states that treat every permutation of the qubits alike. There are nine basic symmetric patterns: zero ones, one one, and so on up to eight ones. Their quantum state space is also the space of a single spin-four particle.\n\nThe question is whether noise that respects every spatial rotation must make such a state more directionless. For one proposed score, **the answer is no**. Haobo Ma and Wenlin Zhang reconstruct a spin-four example for which rotation-respecting noise lowers the order-seven trace-distance anticoherence score by exactly\n\n$$\n\\frac{95}{90552}.\n$$\n\nThat small decrease is decisive: a rule asserting that the score never decreases is a universal statement, so one admissible exception disproves it. The example uses a mixed state, meaning a probabilistic mixture rather than one pure quantum state. It addresses the full mixed-state definition, which allows retaining seven out of eight qubits.\n\n## A score built from a smaller view\n\nFirst consider an ordinary probability list. A fair eight-outcome die has probabilities $1/8$ in every slot. To measure a list's departure from fairness, add its absolute deviations from $1/8$. A list can move closer to uniform in some slots and farther away in others; the total decides.\n\nA quantum state is described by a density matrix: a positive semidefinite matrix whose trace is one. Its eigenvalues form a probability list. For a diagonal matrix, the diagonal entries themselves are that list. Off-diagonal entries contain quantum coherence, so a general density matrix carries more information than a classical distribution.\n\nTo examine order $t$, discard $8-t$ qubits mathematically, by a partial trace. Write the retained state as $\\rho_t$. Because the original state is symmetric, the retained symmetric space has $t+1$ basic patterns. The reference state is $I/(t+1)$, equally weighted on those patterns. Here $I$ is the identity matrix on that space. This is uniformity on the **symmetric space**, whose dimension is $t+1$, rather than on the full $2^t$-dimensional qubit space.\n\nThe candidate score is\n\n$$\n\\begin{aligned}\nA_t(\\rho)&=1-\\frac{\\|\\rho_t-I/(t+1)\\|_1}{K_t},\\\\\nK_t&=\\frac{2t}{t+1}.\n\\end{aligned}\n$$\n\nThe trace norm $\\|X\\|_1$ adds the singular values of $X$; for the diagonal Hermitian differences in this example, it adds absolute diagonal entries. The constant $K_t$ is the largest possible distance of a state from the uniform reference. Thus a smaller distance gives a larger score. The complete definition and normalization argument appear in [the precise statements](statements.md#setting).\n\n## What does rotation-respecting noise mean?\n\nA quantum channel is a linear transformation of states that preserves total probability and remains positive even when an untouched auxiliary system is present. Those requirements are called trace preservation and complete positivity. They ensure that the transformation is legitimate quantum noise.\n\nRotation covariance says that rotating first and applying the noise gives the same result as applying the noise first and then rotating. It is a statement about how the channel treats directions. It does not say that the noise consists of choosing a rotation at random.\n\nJ. Denis, T. Lacaille, J. Martin and E. Serrano-Ensástiga proposed that the score should satisfy\n\n$$\nA_t(\\Phi(\\rho))\\geq A_t(\\rho).\n$$\n\nfor every such covariant channel $\\Phi$, every density matrix and every mixed-state order $1\\leq t\\leq N=2j$. Their discussion after Proposition 2 in arXiv:2605.29436v1 left the trace-distance case open, supported by numerical evidence. The present paper supplies an exact counterexample to that proposed property, called axiom (T4).\n\n## The counterexample becomes arithmetic\n\nThe nine input probabilities, in order of the number of ones, are\n\n$$\n\\begin{aligned}\np&=v/1764,\\\\\nv&=(209,92,560,0,441,\\\\\n&\\qquad 0,294,168,0).\n\\end{aligned}\n$$\n\nAll are nonnegative and their numerators add to 1764. Several are positive, so this diagonal state is mixed. The channel is built from quadratic combinations of the three spin components. Summing over all Cartesian directions makes its rotational symmetry visible; a separate identity proves its probability normalization. The [construction and proof](statements.md#construction) give these matrices explicitly.\n\nWhy can we reduce eight qubits to seven using school arithmetic? In a symmetric pattern with $r$ ones, the discarded qubit is 1 with probability $r/8$ and 0 with probability $(8-r)/8$. To retain exactly $k$ ones, either start with $k$ and discard 0, or start with $k+1$ and discard 1. Therefore\n\n$$\n\\begin{aligned}\np_k^{(7)}&=\\frac{8-k}{8}p_k+\\frac{k+1}{8}p_{k+1},\\\\\n&0\\leq k\\leq7.\n\\end{aligned}\n$$\n\nFor instance, the first retained probability is $209/1764+(92/1764)/8=1/8$. Carrying this out for input and output gives two eight-entry distributions, displayed on separate lines:\n\n$$\np^{(7)}=\\frac1{168}(21,21,40,21,21,21,21,2).\n$$\n\n$$\n\\begin{aligned}\nq^{(7)}&=w/517440,\\\\\nw&=(69468,87252,64205,82635,\\\\\n&\\qquad 78360,59892,43533,32095).\n\\end{aligned}\n$$\n\nIn the input, six entries already equal $1/8=21/168$. The remaining entries deviate by $+19/168$ and $-19/168$. In the output, the uniform comparison numerator is $64680$. Adding the absolute deviations yields\n\n$$\nD_{\\mathrm{in}}=\\frac{19}{84},\n$$\n\n$$\nD_{\\mathrm{out}}=\\frac{3933}{17248}.\n$$\n\nThe output is slightly farther from uniform:\n\n$$\nD_{\\mathrm{out}}-D_{\\mathrm{in}}=\\frac{95}{51744}>0.\n$$\n\nSince $K_7=7/4$, subtracting the normalized distance from one reverses this increase:\n\n$$\nA_7(\\Phi(\\rho))-A_7(\\rho)=-\\frac{95}{90552}<0.\n$$\n\nThe essential point is the sign, certified by fractions rather than a floating-point approximation. The [explicit-witness theorem](statements.md#exact-decrease) proves all the channel hypotheses as well as the strict decrease.\n\n## Where the intuitive argument breaks\n\nTrace distance contracts under a quantum channel. That familiar principle compares two states acted on by the **same channel on the same space**. Here the score is measured after discarding qubits. Rotation covariance of the nine-level channel does not provide a channel on seven-qubit reductions that reproduces its action for every input. That missing passage is where the tempting proof fails.\n\nThere are two instructive controls. If the noise really is a probabilistic mixture of rotations, each rotation passes through the partial trace, and convexity of the trace norm gives the proposed inequality. At full order $t=8$, the channel fixes the uniform spin-four state, so ordinary trace-norm contraction also gives the inequality. The counterexample occupies the gap between those facts. Their arguments are given in [the boundary cases](statements.md#boundaries).\n\nA focused film follows the probabilities and the missing passage between the full and reduced systems.\n\n::: {.film src=\"001-symmetry-and-distance\"}\nSymmetry, reduction and the exact sign of the counterexample. English narration with aligned Chinese and English subtitles.\n:::\n\n## How far does the answer reach?\n\nFor this same state and channel, the trace-distance score increases at orders $1,2,3,4,5,6,8$ and decreases at order 7. A different candidate, based on fidelity, increases at all eight orders. The [all-order proposition](statements.md#sibling-orders) gives exact trace changes and rational certificates for the fidelity signs. A single successful test of fidelity does not prove its universal monotonicity.\n\nThe paper leaves open the universal fidelity question, the trace-distance question restricted to mixed-state orders $t\\leq N/2$, and pure-input violations in the usual range $t\\leq j$. It does not determine the smallest spin or order at which a violation can occur. The source's established purity and Hilbert–Schmidt results remain valid. Its convex-roof proposition is conditional on the total score satisfying the axioms; the counterexample shows that this hypothesis fails for the trace-distance candidate on the full mixed-state domain.\n\nThe public Lean theorem proves that the universal mixed-state trace-distance assertion is false; see [@universal-refutation]. The explicit normalized value and the additional manuscript statements are distinguished in the precise chapter. The witness was already present in the [upstream formal source](lean:D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result); Ma and Zhang supply a self-contained Cartesian-tensor reconstruction and exact calculation of it.\n\nThe aligned seminar presentation develops this same argument, with technical details in its appendix.\n\n::: {.slides src=\"seminar\"}\nAcademic presentation with speaker notes in Chinese and English.\n:::\n\nSee [sources and contributions](sources.md) for the exact paper version, original literature and focused formalization tasks.\n",
          "environments": [
            {
              "id": "",
              "kind": "film",
              "attrs": {
                "src": "001-symmetry-and-distance"
              },
              "lean": []
            },
            {
              "id": "",
              "kind": "slides",
              "attrs": {
                "src": "seminar"
              },
              "lean": []
            }
          ]
        },
        {
          "path": "books/denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance/en/SUMMARY.md",
          "blob": "6ca6ecd8738e5d6dbe99e0e81631f2c032c05420",
          "sha256": "3e415b23f1a7eb203fa8207a1fb2430c38d2c5a0f17cd093d11ce5d6422c487b",
          "text": "# Summary\n\n- [Symmetric noise and reduced distance](README.md)\n- [Precise statements and proofs](statements.md)\n- [Sources and contributions](sources.md)\n",
          "environments": []
        },
        {
          "path": "books/denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance/en/sources.md",
          "blob": "1bbbfd697686a3a5f67d829bb2e29267d2fd10b4",
          "sha256": "a7a81b73ea801a2ad1cac4573c1caae079a03b316a6429bed1a3a06e86852961",
          "text": "# Sources and contributions\n\nThis book explains version 4 of the public paper by Haobo Ma and Wenlin Zhang: [exact-version DOI 10.5281/zenodo.23884885](https://doi.org/10.5281/zenodo.23884885). The [concept DOI 10.5281/zenodo.23884884](https://doi.org/10.5281/zenodo.23884884) groups versions. The paper and this explanation are provided under CC BY 4.0. Haobo Ma is affiliated with Chrono AI, Singapore; Wenlin Zhang with the National University of Singapore and Chrono AI, Singapore.\n\n## Research context\n\n- J. Denis, T. Lacaille, J. Martin and E. Serrano-Ensástiga, *Total, quantum, and classical measures of anticoherence for mixed spin states*, [arXiv:2605.29436v1](https://arxiv.org/abs/2605.29436v1), [DOI](https://doi.org/10.48550/arXiv.2605.29436). Section II.B, equations (7)–(8), states (T4); Section III.A.2, equation (22) at $p=1$, is the trace-distance candidate. Section III.A.3, equation (26), gives the fidelity candidate. The convex-roof result in Section III.B.2, Proposition 6, assumes that the total score satisfies the axioms.\n- D. Baguette and J. Martin, *Anticoherence measures for pure spin states*, Physical Review A **96**, 032304 (2017), [DOI](https://doi.org/10.1103/PhysRevA.96.032304). This supplies context for pure-state scores.\n- T. Aschieri, B. Ruba and J. P. Solovej, *SU(2)-equivariant quantum channels: semiclassical analysis*, Communications in Mathematical Physics **405**, 298 (2024), [DOI](https://doi.org/10.1007/s00220-024-05178-1). The present channel normalization and covariance arguments are direct calculations and do not use a classification theorem from that work.\n\n## Mathematical evidence and contribution opportunities\n\n[@universal-refutation] corresponds to the public Lean theorem negating the universal assertion on the full mixed-state range. The [formal source](lean:D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result) already contains the witness and proofs of its admissibility, output and reduced distances; the paper reconstructs that existing witness. The exact normalized decrement, general-spin identity and all-order comparison retain their written proofs and the following shared requests:\n\n- [Exact decrement: reuse the existing witness and distances, adding the normalizer equality and a usable statement](https://github.com/the-omega-institute/trureturing-requests/issues/250), [@exact-decrease].\n\n- [General spin quadrupole identity: an independent algebraic result](https://github.com/the-omega-institute/trureturing-requests/issues/251), [@quadrupole-normalization].\n\n- [All-order comparison: reuse the output and reductions and certify fidelity signs](https://github.com/the-omega-institute/trureturing-requests/issues/252), [@sibling-orders].\n\nCoordinate the scope on the corresponding request, then submit a focused PR from a contributor fork directly to [trureturing dev](https://github.com/the-omega-institute/trureturing/blob/dev/docs/CONTRIBUTING.md), following its existing admission and review rules. The already proved universal negation needs no duplicate proof.\n\n",
          "environments": []
        },
        {
          "path": "books/denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance/en/statements.md",
          "blob": "bb5b4ba565352e0cd59c6b5ebe0b7e2d1fa18bb4",
          "sha256": "a5bd59d8258d4baaee30418be14a0a1ef1583db59131d2e90316fa7e1466719c",
          "text": "# Precise statements and proofs\n\n## Setting {#setting}\n\nLet $N\\geq1$ be an integer and $j=N/2$. Work on the $(N+1)$-dimensional symmetric subspace of $N$ qubits, in the normalized Dicke basis $|D_N^r\\rangle$, $0\\leq r\\leq N$. A density matrix is positive semidefinite with trace one. The reduction $\\rho_t$ is the ordinary partial trace over $N-t$ qubits, expressed in the normalized symmetric basis. For $1\\leq t\\leq N$, set\n\n$$\nA_t(\\rho)=1-\\frac{\\|\\rho_t-I/(t+1)\\|_1}{K_t},\n$$\n\n$$\nK_t=\\max_{\\sigma\\geq0,\\,\\operatorname{Tr}\\sigma=1}\n\\|\\sigma-I/(t+1)\\|_1=\\frac{2t}{t+1}.\n$$\n\nThe norm is unhalved. To prove the last equality, diagonalize $\\sigma$ and write its eigenvalue probability vector as a convex combination of simplex vertices. Convexity bounds the distance by its value $2t/(t+1)$ at any vertex. Each vertex is a density matrix attaining the bound. In particular $K_t>0$ for $t\\geq1$; $t=0$ is excluded. Halving both the norm and its maximum gives the same score.\n\nCall $\\Phi$ covariant when it is completely positive, trace preserving, and\n\n$$\n\\Phi(U X U^\\dagger)=U\\Phi(X)U^\\dagger.\n$$\n\nfor every matrix $X$ and every spin-$j$ representation $U$ of a single-qubit SU(2) rotation.\n::: {.theorem #universal-refutation title=\"Failure of universal monotonicity\" mathesis=\"collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1\" lean=\"D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result\"}\nIt is false that for every integer $N\\geq1$, every integer $1\\leq t\\leq N$, every covariant channel $\\Phi$ as above and every density matrix $\\rho$, one has $A_t(\\rho)\\leq A_t(\\Phi(\\rho))$.\n:::\n\n::: proof\nThe public formal declaration is exactly the negation of this universal assertion. The explicit witness below explains its mechanism; the exact normalized decrement is a separate statement.\n:::\n\n## The explicit construction {#construction}\n\nTake $N=8$. Order the basis by $r=0,\\ldots,8$ and take out-of-range basis vectors as zero:\n\n$$\n\\begin{aligned}\nJ_z|r\\rangle&=(4-r)|r\\rangle,\\\\\nJ_+|r\\rangle&=\\sqrt{r(9-r)}|r-1\\rangle.\n\\end{aligned}\n$$\n\n$$\n\\begin{aligned}\nJ_-&=J_+^\\dagger,\\\\\nJ_x&=(J_++J_-)/2,\\\\\nJ_y&=(J_+-J_-)/(2i).\n\\end{aligned}\n$$\n\n$$\n\\begin{aligned}\nQ_{ab}&=\\frac12(J_aJ_b+J_bJ_a)-\\frac{20}{3}\\delta_{ab}I,\\\\\n&\\qquad a,b\\in\\{x,y,z\\}.\n\\end{aligned}\n$$\n\n$$\n\\Phi(X)=\\frac3{770}\\sum_{a,b}Q_{ab}XQ_{ab}.\n$$\n\n$$\n\\begin{aligned}\n\\rho&=\\operatorname{diag}(v)/1764,\\\\\nv&=(209,92,560,0,441,\\\\\n&\\qquad 0,294,168,0).\n\\end{aligned}\n$$\n::: {.theorem #exact-decrease title=\"Exact decrease for the spin-four witness\" mathesis=\"collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1\" status=\"written-proof\" proof=\"pf-exact-decrease\" doi=\"10.5281/zenodo.23884885\" source=\"Theorem 1\" request=\"https://github.com/the-omega-institute/trureturing-requests/issues/250\"}\nThe displayed $\\Phi$ is completely positive, trace preserving and SU(2)-covariant; $\\rho$ is a mixed density matrix, and\n\n$$\nA_7(\\Phi(\\rho))-A_7(\\rho)=-\\frac{95}{90552}<0.\n$$\n\nConsequently the trace-distance candidate fails (T4) on the full mixed-state domain.\n:::\n\n::: {.proof #pf-exact-decrease}\nBy [@quadrupole-normalization] below, $\\sum Q_{ab}^2=(770/3)I$. Thus $\\sqrt{3/770}Q_{ab}$ are normalized Kraus operators: the operator-sum expression gives complete positivity and normalization gives trace preservation. All $Q_{ab}$ are Hermitian, so the channel is also unital.\n\nFor every spin rotation $U$ there is a real orthogonal matrix $R$ with $UJ_aU^\\dagger=\\sum_cR_{ac}J_c$. Hence\n\n$$\nUQ_{ab}U^\\dagger=\\sum_{c,d}R_{ac}R_{bd}Q_{cd}.\n$$\n\nInsert this in the channel sum. The two orthogonality contractions $\\sum_aR_{ac}R_{ae}=\\delta_{ce}$ and $\\sum_bR_{bd}R_{bf}=\\delta_{df}$ leave $\\Phi(UXU^\\dagger)$. This proves covariance for every rotation and every matrix. The state entries are nonnegative, sum to one and have more than one positive entry, proving mixedness.\n\nThe exact channel evaluation and partial-trace derivation are in [the calculation appendix](#calculation). They give\n\n$$\n\\|\\rho_7-I/8\\|_1=\\frac{19}{84},\n$$\n\n$$\n\\|[\\Phi(\\rho)]_7-I/8\\|_1=\\frac{3933}{17248}.\n$$\n\n$$\n\\frac{3933}{17248}-\\frac{19}{84}=\\frac{95}{51744}.\n$$\nDivide by the positive $K_7=7/4$ and use the minus sign in the score to obtain the exact decrement. This expands the manuscript Theorem 1 and Sections 2–3.\n:::\n::: {.lemma #quadrupole-normalization title=\"Quadrupole normalization for general spin\" mathesis=\"collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s2\" status=\"written-proof\" proof=\"pf-quadrupole-normalization\" doi=\"10.5281/zenodo.23884885\" source=\"Lemma 1\" request=\"https://github.com/the-omega-institute/trureturing-requests/issues/251\"}\nLet finite-dimensional Hermitian spin operators satisfy $[J_a,J_b]=i\\sum_c\\epsilon_{abc}J_c$ and $\\sum_aJ_a^2=CI$, where $C=j(j+1)$. Set $S_{ab}=(J_aJ_b+J_bJ_a)/2$ and $Q_{ab}=S_{ab}-(C/3)\\delta_{ab}I$. Then\n\n$$\n\\sum_{a,b}Q_{ab}^2=\\frac{C(4C-3)}6 I.\n$$\n:::\n\n::: {.proof #pf-quadrupole-normalization}\nThe commutation relations and contraction of the Levi-Civita symbols give $\\sum_a[J_a,[J_a,J_b]]=2J_b$. Expanding the left side gives $2CJ_b-2\\sum_aJ_aJ_bJ_a$, so $\\sum_aJ_aJ_bJ_a=(C-1)J_b$. Expand the four terms of the symmetrized product and pair them by renaming indices:\n\n$$\n\\begin{aligned}\n\\sum_{a,b}S_{ab}^2\n&=\\frac12\\sum_{a,b}(J_aJ_bJ_aJ_b+J_aJ_b^2J_a)\\\\\n&=\\frac12\\bigl(C(C-1)+C^2\\bigr)I.\n\\end{aligned}\n$$\nNow use $\\sum_aS_{aa}=CI$ and subtract the scalar trace part:\n\n$$\n\\begin{aligned}\n\\sum_{a,b}Q_{ab}^2\n&=\\left(C^2-\\frac C2-\\frac{C^2}3\\right)I\\\\\n&=\\frac{C(4C-3)}6I.\n\\end{aligned}\n$$\nAt spins zero and one-half the right side is zero and the identity remains valid; one cannot divide by this coefficient to normalize a channel there. For spin four, $C=20$ gives $770/3>0$. Source: manuscript Lemma 1.\n:::\n\n## Calculation appendix: from operators to probabilities {#calculation}\n\nPut $c=\\sqrt{3/3080}$. The same channel is $\\Phi(X)=\\sum_qL_qXL_q^\\dagger$, where\n\n$$\nL_0=(3J_z^2-20I)/\\sqrt{1540},\n$$\n\n$$\n\\begin{aligned}\nL_{+1}&=-c(J_zJ_++J_+J_z),\\\\\nL_{-1}&=c(J_zJ_-+J_-J_z),\n\\end{aligned}\n$$\n\n$$\nL_{+2}=cJ_+^2,\\qquad L_{-2}=cJ_-^2.\n$$\n\nTo verify equality with the Cartesian sum, use $Q_{xx}+Q_{yy}=-Q_{zz}$, $J_zJ_\\pm+J_\\pm J_z=2(Q_{xz}\\pm iQ_{yz})$ and $J_\\pm^2=Q_{xx}-Q_{yy}\\pm2iQ_{xy}$. For Hermitian $A,B$,\n\n$$\n\\begin{aligned}\n&(A+iB)X(A-iB)+(A-iB)X(A+iB)\\\\\n&\\hspace{2em}=2AXA+2BXB.\n\\end{aligned}\n$$\nWith $D=Q_{xx}-Q_{yy}$, also\n\n$$\nQ_{xx}XQ_{xx}+Q_{yy}XQ_{yy}\n=\\frac12(DXD+Q_{zz}XQ_{zz}).\n$$\nAfter cancellation of the plus/minus cross terms, the coefficients of $Q_{zz}XQ_{zz}$, $DXD$, and each distinct off-diagonal symmetric component $Q_{ab}XQ_{ab}$ are $9/1540$, $3/1540$, and $3/385$, respectively, agreeing with the Cartesian expression.\n\nEach input column of each $L_q$ has one possible output. At $m=4-r$, the shifts and squared amplitudes are below; out-of-range amplitudes vanish:\n\n- $L_0$: $r\\mapsto r$, $(3m^2-20)^2/1540$.\n- $L_{+1}$: $r\\mapsto r-1$, $3(2m+1)^2[20-m(m+1)]/3080$.\n- $L_{-1}$: $r\\mapsto r+1$, $3(2m-1)^2[20-m(m-1)]/3080$.\n- $L_{+2}$: $r\\mapsto r-2$, $3[20-m(m+1)][20-(m+1)(m+2)]/3080$.\n- $L_{-2}$: $r\\mapsto r+2$, $3[20-m(m-1)][20-(m-1)(m-2)]/3080$.\nMultiply each input probability by the corresponding weight and sum by output position to obtain\n\n$$\n\\begin{aligned}\n\\Phi(\\rho)&=\\operatorname{diag}(u)/194040,\\\\\nu&=(22288,30100,25528,13149,45540,\\\\\n&\\qquad 10584,24654,11613,10584).\n\\end{aligned}\n$$\nThe reduction formula follows from normalized Dicke splitting:\n\n$$\n|D_N^r\\rangle=\\sum_k\n\\sqrt{\\frac{\\binom tk\\binom{N-t}{r-k}}{\\binom Nr}}\n|D_t^k\\rangle\\otimes|D_{N-t}^{r-k}\\rangle.\n$$\nThe numerator counts strings with $k$ ones in the first block and $r-k$ in the second, out of all weight-$r$ strings counted by the denominator. Distinct weights of the second block are orthogonal, so partial trace removes cross terms. Thus a diagonal input stays diagonal after reduction, with\n\n$$\np_k^{(t)}=\\sum_{r=0}^N p_r\n\\frac{\\binom tk\\binom{N-t}{r-k}}{\\binom Nr},\\qquad 0\\leq k\\leq t.\n$$\nTake out-of-range binomial coefficients as zero. For $N=8,t=7$ this becomes $p_k^{(7)}=(8-k)p_k/8+(k+1)p_{k+1}/8$. The input and output give, respectively,\n\n$$\n\\rho_7=\\frac1{168}\\operatorname{diag}(21,21,40,21,21,21,21,2).\n$$\n\n$$\n\\begin{aligned}\n[\\Phi(\\rho)]_7&=\\operatorname{diag}(w)/517440,\\\\\nw&=(69468,87252,64205,82635,\\\\\n&\\qquad 78360,59892,43533,32095).\n\\end{aligned}\n$$\nThe uniform numerators are 21 and 64680. Absolute deviations sum to $38/168=19/84$ and $117990/517440=3933/17248$, completing the calculation used in [@exact-decrease].\n::: {.proposition #sibling-orders title=\"All orders for the same witness\" mathesis=\"collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s3\" status=\"written-proof\" proof=\"pf-sibling-orders\" doi=\"10.5281/zenodo.23884885\" source=\"Proposition 1\" request=\"https://github.com/the-omega-institute/trureturing-requests/issues/252\"}\nFor the displayed $\\rho,\\Phi$, the fidelity candidate\n\n$$\nA_t^F(\\sigma)=\\frac{(\\operatorname{Tr}\\sqrt{\\sigma_t})^2-1}{t}\n$$\n\nstrictly increases for every integer $t=1,\\ldots,8$. The trace-distance candidate strictly increases for $t=1,\\ldots,6,8$ and strictly decreases for $t=7$.\n:::\n\n::: {.proof #pf-sibling-orders}\nApply the binomial reduction formula above to input and output. All changes below mean output minus input. The last column gives integer lower bounds for $10^6\\Delta A_t^F$, all positive.\n\n| $t$ | $\\Delta A_t$ | $10^6\\Delta A_t^F\\geq$ |\n|---|---|---|\n| 1 | $19/784$ | 3663 |\n| 2 | $4275/120736$ | 8574 |\n| 3 | $2831/75460$ | 13085 |\n| 4 | $4959/241472$ | 18296 |\n| 5 | $741/75460$ | 26268 |\n| 6 | $19/2464$ | 38910 |\n| 7 | $-95/90552$ | 62258 |\n| 8 | $3889/17248$ | 365375 |\n\nThe trace column uses only rational arithmetic. For fidelity put $s=10^{15}$ and, for each reduced probability $p$, set $n(p)=\\lfloor\\sqrt{\\lfloor s^2p\\rfloor}\\rfloor$. Since $n(p)^2\\leq s^2p<(n(p)+1)^2$,\n\n$$\n\\frac{n(p)}s\\leq\\sqrt p<\\frac{n(p)+1}s.\n$$\n\nSumming gives nonnegative bounds $L_\\sigma\\leq\\operatorname{Tr}\\sqrt{\\sigma_t}<U_\\sigma$. Squaring preserves the order, so\n\n$$\n\\Delta A_t^F\\geq\n\\frac{L_{\\Phi(\\rho)}^2-U_\\rho^2}{t}.\n$$\n\nThe table integers are floors of $10^6$ times these rational lower bounds, rather than rounded approximations to the actual changes. The manuscript's Proposition 1, Table 1 and exact `siblings.json` certificate give the finite evaluations. The prescription above specifies each enclosure and sign without a floating-point assumption.\n:::\n\n## Boundary cases and scope {#boundaries}\n\nFor a probabilistic mixture of rotations, $\\Phi(\\rho)=\\sum_iw_iU_i\\rho U_i^\\dagger$, $w_i\\geq0$, $\\sum_iw_i=1$, partial trace intertwines collective rotations with retained rotations $V_i$. Thus\n\n$$\n\\begin{aligned}\n&[\\Phi(\\rho)]_t-\\frac{I}{t+1}\\\\\n&\\qquad=\\sum_iw_i V_i\\left(\\rho_t-\\frac{I}{t+1}\\right)V_i^\\dagger.\n\\end{aligned}\n$$\n\nConvexity and unitary invariance of the trace norm imply $A_t(\\Phi(\\rho))\\geq A_t(\\rho)$. Since our example reverses this, its channel is outside this subclass.\n\nAt full order $t=N$, covariance makes $\\Phi(I/(N+1))$ invariant. Irreducibility makes it scalar, and trace preservation fixes it as $I/(N+1)$. For Hermitian $X=X_+-X_-$ with $X_\\pm\\geq0$, positivity and trace preservation give\n\n$$\n\\|\\Phi(X)\\|_1\\leq\\operatorname{Tr}\\Phi(X_+)+\\operatorname{Tr}\\Phi(X_-)\n=\\|X\\|_1.\n$$\n\nApply this to $X=\\rho-I/(N+1)$ to prove full-order monotonicity. These are the arguments in manuscript Section 4. Neither proves monotonicity for an arbitrary reduced order. The counterexample has $t=7>N/2=4$ and a mixed input. The restricted mixed-state and pure-input questions, and minimal spin/order, remain unsettled by this example.\n",
          "environments": [
            {
              "id": "universal-refutation",
              "kind": "theorem",
              "attrs": {
                "title": "Failure of universal monotonicity",
                "mathesis": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1",
                "lean": "D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result"
              },
              "lean": [
                "D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result"
              ]
            },
            {
              "id": "",
              "kind": "proof",
              "attrs": {},
              "lean": []
            },
            {
              "id": "exact-decrease",
              "kind": "theorem",
              "attrs": {
                "title": "Exact decrease for the spin-four witness",
                "mathesis": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1",
                "status": "written-proof",
                "proof": "pf-exact-decrease",
                "doi": "10.5281/zenodo.23884885",
                "source": "Theorem 1",
                "request": "https://github.com/the-omega-institute/trureturing-requests/issues/250"
              },
              "lean": []
            },
            {
              "id": "pf-exact-decrease",
              "kind": "proof",
              "attrs": {},
              "lean": []
            },
            {
              "id": "quadrupole-normalization",
              "kind": "lemma",
              "attrs": {
                "title": "Quadrupole normalization for general spin",
                "mathesis": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s2",
                "status": "written-proof",
                "proof": "pf-quadrupole-normalization",
                "doi": "10.5281/zenodo.23884885",
                "source": "Lemma 1",
                "request": "https://github.com/the-omega-institute/trureturing-requests/issues/251"
              },
              "lean": []
            },
            {
              "id": "pf-quadrupole-normalization",
              "kind": "proof",
              "attrs": {},
              "lean": []
            },
            {
              "id": "sibling-orders",
              "kind": "proposition",
              "attrs": {
                "title": "All orders for the same witness",
                "mathesis": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s3",
                "status": "written-proof",
                "proof": "pf-sibling-orders",
                "doi": "10.5281/zenodo.23884885",
                "source": "Proposition 1",
                "request": "https://github.com/the-omega-institute/trureturing-requests/issues/252"
              },
              "lean": []
            },
            {
              "id": "pf-sibling-orders",
              "kind": "proof",
              "attrs": {},
              "lean": []
            }
          ]
        },
        {
          "path": "books/denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance/zh/README.md",
          "blob": "a63f283a5ad00d7f982d833922fc2666d8229a79",
          "sha256": "413f7aa162b885c675819b1474b1fa44163cd69d2db59dc5e8638f63e2db0134",
          "text": "# 对称的噪声，能让量子态更有方向性吗？\n\n设想八个相同的量子二能级系统，称为量子比特。我们只考虑交换任意两个比特都不改变的对称态。这样的空间有九种基本模式：处于状态 1 的比特数从零到八。它也是一个自旋为四的粒子的状态空间。\n\n问题是：如果噪声对每一种空间旋转都一视同仁，它是否必然让量子态更“没有方向性”？对一种用迹距离定义的评分，**答案是否定的**。Haobo Ma 与 Wenlin Zhang 重建了一个自旋四的例子：保持旋转协变性的噪声，使七阶反相干性评分精确下降\n\n$$\n\\frac{95}{90552}.\n$$\n\n下降虽然很小，却足以推翻“永不下降”的普遍断言。这个例子使用混合态，也就是概率混合，而不是单个纯量子态。它针对允许保留八个比特中的七个比特的完整混合态定义。\n\n## 从一个较小的窗口评分\n\n先想普通的概率列表。公平的八面骰子，每一面的概率都是 $1/8$。将各项与 $1/8$ 的差取绝对值，再相加，就能衡量它偏离均匀的程度。有些项靠近均匀值，另一些项远离均匀值，最终要看总和。\n\n量子态由密度矩阵描述：它是半正定矩阵，迹等于一。它的特征值组成一个概率列表。对角矩阵的对角元就是这个列表；一般矩阵的非对角元还记录量子相干信息，因此量子态比普通概率分布包含更多内容。\n\n研究 $t$ 阶时，用偏迹在数学上丢弃 $8-t$ 个比特，把保留的状态记作 $\\rho_t$。原态具有交换对称性，所以保留的对称空间有 $t+1$ 种基本模式。比较基准是 $I/(t+1)$，即这些模式的等权混合；$I$ 是该空间的单位矩阵。这里的均匀性是在维数为 $t+1$ 的**对称空间**中定义的，而不是在维数为 $2^t$ 的整个比特空间中定义的。\n\n候选评分为\n\n$$\n\\begin{aligned}\nA_t(\\rho)&=1-\\frac{\\|\\rho_t-I/(t+1)\\|_1}{K_t},\\\\\nK_t&=\\frac{2t}{t+1}.\n\\end{aligned}\n$$\n\n迹范数 $\\|X\\|_1$ 是奇异值之和；本例中的差矩阵是对角厄米矩阵，所以它就是各对角元绝对值之和。$K_t$ 是状态与均匀基准之间可能达到的最大距离。距离越小，评分越大。[精确陈述](statements.md#setting)给出完整定义和归一化论证。\n\n## “尊重旋转”究竟要求什么？\n\n量子信道是对状态的线性变换。它既保持总概率，也要求在附加一个不受操作的辅助系统后仍保持正性。这两个条件分别称为保迹性和完全正性，保证变换是合法的量子噪声。\n\n旋转协变性是说：先旋转再加噪声，与先加噪声再旋转，结果相同。它约束信道如何对待方向，却没有要求噪声必须由“随机选一次旋转”实现。\n\nJ. Denis、T. Lacaille、J. Martin 与 E. Serrano-Ensástiga 提出，对于每个这样的协变信道 $\\Phi$、每个密度矩阵，以及混合态允许的每一阶 $1\\leq t\\leq N=2j$，都应有\n\n$$\nA_t(\\Phi(\\rho))\\geq A_t(\\rho).\n$$\n\n他们在 arXiv:2605.29436v1 的命题 2 之后，报告了支持迹距离情形的数值证据，并将证明留为开放问题。本文给出了这个候选性质，也就是公理 (T4)，的精确反例。\n\n## 反例最后化成分数运算\n\n按照状态 1 的个数排列，九个输入概率为\n\n$$\n\\begin{aligned}\np&=v/1764,\\\\\nv&=(209,92,560,0,441,\\\\\n&\\qquad 0,294,168,0).\n\\end{aligned}\n$$\n\n各项非负，分子之和是 1764。有多个正项，所以这个对角态是混合态。信道由三个自旋分量的二次组合构成。对全部笛卡尔方向求和，让旋转对称性显现出来；另一条恒等式保证概率归一化。[构造与证明](statements.md#construction)会明确写出这些矩阵。\n\n为什么八比特到七比特的约化只需要中学算术？在有 $r$ 个 1 的对称模式中，被丢弃的比特为 1 的概率是 $r/8$，为 0 的概率是 $(8-r)/8$。保留下来有 $k$ 个 1，有两种来源：原来有 $k$ 个，丢掉 0；或者原来有 $k+1$ 个，丢掉 1。因此\n\n$$\n\\begin{aligned}\np_k^{(7)}&=\\frac{8-k}{8}p_k+\\frac{k+1}{8}p_{k+1},\\\\\n&0\\leq k\\leq7.\n\\end{aligned}\n$$\n\n例如，第一项是 $209/1764+(92/1764)/8=1/8$。对输入和输出分别计算，得到下面两个八项分布，分行列出：\n\n$$\np^{(7)}=\\frac1{168}(21,21,40,21,21,21,21,2).\n$$\n\n$$\n\\begin{aligned}\nq^{(7)}&=w/517440,\\\\\nw&=(69468,87252,64205,82635,\\\\\n&\\qquad 78360,59892,43533,32095).\n\\end{aligned}\n$$\n\n输入有六项已经等于 $1/8=21/168$。其余两项分别偏离 $+19/168$ 与 $-19/168$。输出的均匀基准分子为 $64680$。将绝对偏差相加：\n\n$$\nD_{\\mathrm{in}}=\\frac{19}{84},\n$$\n\n$$\nD_{\\mathrm{out}}=\\frac{3933}{17248}.\n$$\n\n输出距离均匀态反而更远了一点：\n\n$$\nD_{\\mathrm{out}}-D_{\\mathrm{in}}=\\frac{95}{51744}>0.\n$$\n\n因为 $K_7=7/4$，从一减去归一化距离后，变化方向反转：\n\n$$\nA_7(\\Phi(\\rho))-A_7(\\rho)=-\\frac{95}{90552}<0.\n$$\n\n关键是这个符号，它由分数运算确定，不依赖浮点近似。[明确见证定理](statements.md#exact-decrease)同时证明信道满足全部前提，以及评分严格下降。\n\n## 直觉在哪一步失效？\n\n迹距离在量子信道作用下会收缩。这个熟悉的原则比较的是：同一个空间上的两个状态，经过**同一个信道**。这里却是在丢弃部分比特后评分。九能级信道的旋转协变性，并没有提供一个只作用在七比特约化态上、又能对每个输入重现原操作的信道。试图证明单调性的推理，恰恰缺少这一步。\n\n有两个有帮助的对照。如果噪声确实是旋转的概率混合，每一次旋转都能穿过偏迹，再用迹范数的凸性，就得到所提不等式。在完整阶数 $t=8$，协变信道固定自旋四空间的均匀态，普通的迹范数收缩也能给出不等式。反例位于这两个事实之间。[边界情形](statements.md#boundaries)给出论证。\n\n下面的短片沿着概率的变化，解释完整系统与约化系统之间缺少的那一步。\n\n::: {.film src=\"001-symmetry-and-distance\"}\n对称性、约化与反例的精确符号。英文旁白，配逐句对齐的中英文字幕。\n:::\n\n## 这个答案覆盖多大范围？\n\n对同一个状态和信道，迹距离评分在 $1,2,3,4,5,6,8$ 阶上升，只在第七阶下降。另一种基于保真度的候选评分在八个阶数上都上升。[全部阶数的命题](statements.md#sibling-orders)给出精确的迹距离变化和保真度符号的有理数证书。保真度在这一个例子中通过检验，并不证明它普遍单调。\n\n本文仍未解决保真度的普遍问题、把混合态阶数限制在 $t\\leq N/2$ 时的迹距离问题，以及通常范围 $t\\leq j$ 内的纯输入反例问题；它也没有确定最小的反例自旋或阶数。原文已证的纯度与 Hilbert–Schmidt 结果保持有效。原文的凸屋顶命题以总评分满足各项公理为前提；本反例说明，迹距离候选量在完整混合态范围不满足这个前提。\n\n公开 Lean 定理证明的是普遍混合态迹距离断言为假，见 [@universal-refutation]。精确的归一化下降值和其余书面结论，在下一章分别注明。见证已存在于[上游形式化源码](lean:D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result)；Ma 与 Zhang 给出了它的自足笛卡尔张量重建及精确计算。\n\n中英文研讨报告沿着同一个论证展开，技术细节放在附录。\n\n::: {.slides src=\"seminar\"}\n带中英文讲者备注的学术报告。\n:::\n\n[来源与参与](sources.md)列出精确版本、原始文献及范围明确的形式化任务。\n",
          "environments": [
            {
              "id": "",
              "kind": "film",
              "attrs": {
                "src": "001-symmetry-and-distance"
              },
              "lean": []
            },
            {
              "id": "",
              "kind": "slides",
              "attrs": {
                "src": "seminar"
              },
              "lean": []
            }
          ]
        },
        {
          "path": "books/denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance/zh/SUMMARY.md",
          "blob": "e9835293b5a9e7ba37432b9a5fbb6f0639e56109",
          "sha256": "6f0addc53a265f259c108a186447a0b0df81d5983d552504aa6f39f96d4bc03e",
          "text": "# Summary\n\n- [对称噪声与局部距离](README.md)\n- [精确陈述与证明](statements.md)\n- [来源与参与](sources.md)\n",
          "environments": []
        },
        {
          "path": "books/denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance/zh/sources.md",
          "blob": "19883c8d412d05e9a100e9c33bbdfda6e4476fee",
          "sha256": "5e70439fd09bbc928214ce09fdb6d95edbe7429e43940471cfdea2b02340653c",
          "text": "# 来源与参与\n\n本书解释 Haobo Ma 与 Wenlin Zhang 的公开论文第 4 版：[精确版本 DOI：10.5281/zenodo.23884885](https://doi.org/10.5281/zenodo.23884885)。概念 DOI [10.5281/zenodo.23884884](https://doi.org/10.5281/zenodo.23884884) 聚合各版本。论文及本书按 CC BY 4.0 提供。Haobo Ma 的机构为 Chrono AI（新加坡）；Wenlin Zhang 的机构为新加坡国立大学与 Chrono AI（新加坡）。\n\n## 研究脉络\n\n- J. Denis、T. Lacaille、J. Martin 与 E. Serrano-Ensástiga，*Total, quantum, and classical measures of anticoherence for mixed spin states*，[arXiv:2605.29436v1](https://arxiv.org/abs/2605.29436v1)，[DOI](https://doi.org/10.48550/arXiv.2605.29436)。第 II.B 节式 (7)–(8) 给出 (T4)，第 III.A.2 节式 (22) 的 $p=1$ 是迹距离候选量；第 III.A.3 节式 (26) 是保真度候选量。第 III.B.2 节命题 6 的凸屋顶结论带有总评分满足公理的前提。\n- D. Baguette 与 J. Martin，*Anticoherence measures for pure spin states*，Physical Review A **96**, 032304 (2017)，[DOI](https://doi.org/10.1103/PhysRevA.96.032304)。这是纯态评分的相关背景。\n- T. Aschieri、B. Ruba 与 J. P. Solovej，*SU(2)-equivariant quantum channels: semiclassical analysis*，Communications in Mathematical Physics **405**, 298 (2024)，[DOI](https://doi.org/10.1007/s00220-024-05178-1)。本文的信道归一化与协变证明直接计算，不依赖该文的分类。\n\n## 数学证据与可参与工作\n\n[@universal-refutation] 对应公开 Lean 定理。它否定完整混合态范围的全称命题。[形式化源码](lean:D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result)已经包含本见证及其合法性、输出和约化距离的证明；本文重建了这个既有见证。精确归一化下降、一般自旋恒等式和全部阶数的比较分别保留书面证明及以下共用请求：\n\n- [精确下降：复用既有见证与距离，补足归一化等式和可引用陈述](https://github.com/the-omega-institute/trureturing-requests/issues/250)，[@exact-decrease]。\n\n- [一般自旋四极恒等式：不依赖反例的独立代数结果](https://github.com/the-omega-institute/trureturing-requests/issues/251)，[@quadrupole-normalization]。\n\n- [全部阶数的比较：复用既有输出与约化，给出精确保真度符号](https://github.com/the-omega-institute/trureturing-requests/issues/252)，[@sibling-orders]。\n\n参与者可在对应请求中协调范围，再从自己的 fork 向 [trureturing 的 dev 分支](https://github.com/the-omega-institute/trureturing/blob/dev/docs/CONTRIBUTING.md)提交聚焦的 PR，遵守上游现有准入与评审规则。已有的普遍否定不需要重复证明。\n\n",
          "environments": []
        },
        {
          "path": "books/denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance/zh/statements.md",
          "blob": "7e21ae55a73ff9a75b8aeafdeb0886c1d3b6f64f",
          "sha256": "51265af0ca1c0c25631759073495f55feba9dd79dfea63649a4548f240e5b73b",
          "text": "# 精确陈述与证明\n\n## 设定 {#setting}\n\n设整数 $N\\geq1$，$j=N/2$。在 $N$ 个比特的 $(N+1)$ 维对称子空间工作，使用归一化 Dicke 基 $|D_N^r\\rangle$，$0\\leq r\\leq N$。密度矩阵半正定，且迹等于一。$\\rho_t$ 是对 $N-t$ 个比特取普通偏迹后，在归一化对称基下表示的矩阵。对 $1\\leq t\\leq N$，定义\n\n$$\nA_t(\\rho)=1-\\frac{\\|\\rho_t-I/(t+1)\\|_1}{K_t},\n$$\n\n$$\nK_t=\\max_{\\sigma\\geq0,\\,\\operatorname{Tr}\\sigma=1}\n\\|\\sigma-I/(t+1)\\|_1=\\frac{2t}{t+1}.\n$$\n\n范数不乘二分之一。最后一个等式这样证明：将 $\\sigma$ 对角化，把特征值概率向量写成概率单纯形顶点的凸组合。由凸性，距离不超过任意顶点处的值 $2t/(t+1)$。每个顶点对应的密度矩阵都取到此值。因此 $t\\geq1$ 时 $K_t>0$；不包括 $t=0$。若同时将范数和最大值减半，评分不变。\n\n称 $\\Phi$ 协变，是指它完全正、保迹，且对每个矩阵 $X$ 和每个单比特 SU(2) 旋转的自旋 $j$ 表示 $U$，都有\n\n$$\n\\Phi(U X U^\\dagger)=U\\Phi(X)U^\\dagger.\n$$\n::: {.theorem #universal-refutation title=\"普遍单调性为假\" mathesis=\"collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1\" lean=\"D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result\"}\n并非对每个整数 $N\\geq1$、每个整数 $1\\leq t\\leq N$、每个上述协变信道 $\\Phi$ 以及每个密度矩阵 $\\rho$，都有 $A_t(\\rho)\\leq A_t(\\Phi(\\rho))$。\n:::\n\n::: proof\n公开形式化声明恰好否定这一全称断言。下文的明确见证解释其机制；归一化下降的精确等式是另一个陈述。\n:::\n\n## 明确的构造 {#construction}\n\n取 $N=8$。按 $r=0,\\ldots,8$ 排列基，令越界基向量为零：\n\n$$\n\\begin{aligned}\nJ_z|r\\rangle&=(4-r)|r\\rangle,\\\\\nJ_+|r\\rangle&=\\sqrt{r(9-r)}|r-1\\rangle.\n\\end{aligned}\n$$\n\n$$\n\\begin{aligned}\nJ_-&=J_+^\\dagger,\\\\\nJ_x&=(J_++J_-)/2,\\\\\nJ_y&=(J_+-J_-)/(2i).\n\\end{aligned}\n$$\n\n$$\n\\begin{aligned}\nQ_{ab}&=\\frac12(J_aJ_b+J_bJ_a)-\\frac{20}{3}\\delta_{ab}I,\\\\\n&\\qquad a,b\\in\\{x,y,z\\}.\n\\end{aligned}\n$$\n\n$$\n\\Phi(X)=\\frac3{770}\\sum_{a,b}Q_{ab}XQ_{ab}.\n$$\n\n$$\n\\begin{aligned}\n\\rho&=\\operatorname{diag}(v)/1764,\\\\\nv&=(209,92,560,0,441,\\\\\n&\\qquad 0,294,168,0).\n\\end{aligned}\n$$\n::: {.theorem #exact-decrease title=\"自旋四见证的精确下降\" mathesis=\"collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1\" status=\"written-proof\" proof=\"pf-exact-decrease\" doi=\"10.5281/zenodo.23884885\" source=\"Theorem 1\" request=\"https://github.com/the-omega-institute/trureturing-requests/issues/250\"}\n上述 $\\Phi$ 完全正、保迹且 SU(2) 协变；$\\rho$ 是混合密度矩阵，并且\n\n$$\nA_7(\\Phi(\\rho))-A_7(\\rho)=-\\frac{95}{90552}<0.\n$$\n\n因此迹距离候选量在完整混合态范围不满足 (T4)。\n:::\n\n::: {.proof #pf-exact-decrease}\n由下述 [@quadrupole-normalization]，$\\sum Q_{ab}^2=(770/3)I$。因此 $\\sqrt{3/770}Q_{ab}$ 是满足归一化的 Kraus 算子：其算子和表达式保证完全正，归一化保证保迹。所有 $Q_{ab}$ 厄米，因此该信道也保持单位矩阵。\n\n每个自旋旋转 $U$ 对应一个实正交矩阵 $R$，满足 $UJ_aU^\\dagger=\\sum_cR_{ac}J_c$，因此\n\n$$\nUQ_{ab}U^\\dagger=\\sum_{c,d}R_{ac}R_{bd}Q_{cd}.\n$$\n\n代入信道求和。两次正交收缩 $\\sum_aR_{ac}R_{ae}=\\delta_{ce}$ 和 $\\sum_bR_{bd}R_{bf}=\\delta_{df}$ 留下 $\\Phi(UXU^\\dagger)$，证明对每个旋转及每个矩阵都协变。状态的对角元非负、和为一，且有多个正项，故为混合态。\n\n[计算附录](#calculation)给出信道精确求值和偏迹推导，得到\n\n$$\n\\|\\rho_7-I/8\\|_1=\\frac{19}{84},\n$$\n\n$$\n\\|[\\Phi(\\rho)]_7-I/8\\|_1=\\frac{3933}{17248}.\n$$\n\n$$\n\\frac{3933}{17248}-\\frac{19}{84}=\\frac{95}{51744}.\n$$\n除以正数 $K_7=7/4$，并注意评分中的负号，就得到精确下降。此证明按原稿 Theorem 1 及第 2–3 节展开。\n:::\n::: {.lemma #quadrupole-normalization title=\"一般自旋的四极归一化\" mathesis=\"collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s2\" status=\"written-proof\" proof=\"pf-quadrupole-normalization\" doi=\"10.5281/zenodo.23884885\" source=\"Lemma 1\" request=\"https://github.com/the-omega-institute/trureturing-requests/issues/251\"}\n设有限维厄米自旋算子满足 $[J_a,J_b]=i\\sum_c\\epsilon_{abc}J_c$ 与 $\\sum_aJ_a^2=CI$，其中 $C=j(j+1)$。令 $S_{ab}=(J_aJ_b+J_bJ_a)/2$，$Q_{ab}=S_{ab}-(C/3)\\delta_{ab}I$。则\n\n$$\n\\sum_{a,b}Q_{ab}^2=\\frac{C(4C-3)}6 I.\n$$\n:::\n\n::: {.proof #pf-quadrupole-normalization}\n由交换关系及 Levi-Civita 符号收缩，$\\sum_a[J_a,[J_a,J_b]]=2J_b$。展开左侧得到 $2CJ_b-2\\sum_aJ_aJ_bJ_a$，故 $\\sum_aJ_aJ_bJ_a=(C-1)J_b$。对称化乘积的四项展开后，对指标换名合并：\n\n$$\n\\begin{aligned}\n\\sum_{a,b}S_{ab}^2\n&=\\frac12\\sum_{a,b}(J_aJ_bJ_aJ_b+J_aJ_b^2J_a)\\\\\n&=\\frac12\\bigl(C(C-1)+C^2\\bigr)I.\n\\end{aligned}\n$$\n再用 $\\sum_aS_{aa}=CI$，减去标量迹部分：\n\n$$\n\\begin{aligned}\n\\sum_{a,b}Q_{ab}^2\n&=\\left(C^2-\\frac C2-\\frac{C^2}3\\right)I\\\\\n&=\\frac{C(4C-3)}6I.\n\\end{aligned}\n$$\n自旋零与二分之一时右侧为零，恒等式仍成立；此时不能除以该系数来定义归一化信道。自旋四时 $C=20$，系数为 $770/3>0$。来源：原稿 Lemma 1。\n:::\n\n## 计算附录：从算子到概率 {#calculation}\n\n令 $c=\\sqrt{3/3080}$。同一个信道可写成 $\\Phi(X)=\\sum_q L_qXL_q^\\dagger$，其中\n\n$$\nL_0=(3J_z^2-20I)/\\sqrt{1540},\n$$\n\n$$\n\\begin{aligned}\nL_{+1}&=-c(J_zJ_++J_+J_z),\\\\\nL_{-1}&=c(J_zJ_-+J_-J_z),\n\\end{aligned}\n$$\n\n$$\nL_{+2}=cJ_+^2,\\qquad L_{-2}=cJ_-^2.\n$$\n\n为核对它与笛卡尔求和相等，使用 $Q_{xx}+Q_{yy}=-Q_{zz}$、$J_zJ_\\pm+J_\\pm J_z=2(Q_{xz}\\pm iQ_{yz})$ 以及 $J_\\pm^2=Q_{xx}-Q_{yy}\\pm2iQ_{xy}$。对厄米矩阵 $A,B$，\n\n$$\n\\begin{aligned}\n&(A+iB)X(A-iB)+(A-iB)X(A+iB)\\\\\n&\\hspace{2em}=2AXA+2BXB.\n\\end{aligned}\n$$\n令 $D=Q_{xx}-Q_{yy}$，另有\n\n$$\nQ_{xx}XQ_{xx}+Q_{yy}XQ_{yy}\n=\\frac12(DXD+Q_{zz}XQ_{zz}).\n$$\n两组正负号交叉项抵消后，$Q_{zz}XQ_{zz}$、$DXD$、每个不同的非对角对称分量 $Q_{ab}XQ_{ab}$ 的系数依次为 $9/1540$、$3/1540$、$3/385$，与笛卡尔表达式一致。\n\n每个 $L_q$ 的每一输入列只有一个可能输出。设 $m=4-r$，以下分别列出位移和振幅平方；越界振幅为零：\n\n- $L_0$: $r\\mapsto r$, $(3m^2-20)^2/1540$.\n- $L_{+1}$: $r\\mapsto r-1$, $3(2m+1)^2[20-m(m+1)]/3080$.\n- $L_{-1}$: $r\\mapsto r+1$, $3(2m-1)^2[20-m(m-1)]/3080$.\n- $L_{+2}$: $r\\mapsto r-2$, $3[20-m(m+1)][20-(m+1)(m+2)]/3080$.\n- $L_{-2}$: $r\\mapsto r+2$, $3[20-m(m-1)][20-(m-1)(m-2)]/3080$.\n将输入概率乘相应权重，再按输出位置相加，得到\n\n$$\n\\begin{aligned}\n\\Phi(\\rho)&=\\operatorname{diag}(u)/194040,\\\\\nu&=(22288,30100,25528,13149,45540,\\\\\n&\\qquad 10584,24654,11613,10584).\n\\end{aligned}\n$$\n约化公式来自归一化 Dicke 分解：\n\n$$\n|D_N^r\\rangle=\\sum_k\n\\sqrt{\\frac{\\binom tk\\binom{N-t}{r-k}}{\\binom Nr}}\n|D_t^k\\rangle\\otimes|D_{N-t}^{r-k}\\rangle.\n$$\n分子计算前一块有 $k$ 个 1、后一块有 $r-k$ 个 1 的基字符串数，分母是全部重量为 $r$ 的字符串数。后一块不同重量的向量正交，取偏迹消去交叉项。因此对角输入约化后仍对角，且\n\n$$\np_k^{(t)}=\\sum_{r=0}^N p_r\n\\frac{\\binom tk\\binom{N-t}{r-k}}{\\binom Nr},\\qquad 0\\leq k\\leq t.\n$$\n越界二项式系数取零。代入 $N=8,t=7$，得 $p_k^{(7)}=(8-k)p_k/8+(k+1)p_{k+1}/8$。输入与输出的结果分别为\n\n$$\n\\rho_7=\\frac1{168}\\operatorname{diag}(21,21,40,21,21,21,21,2).\n$$\n\n$$\n\\begin{aligned}\n[\\Phi(\\rho)]_7&=\\operatorname{diag}(w)/517440,\\\\\nw&=(69468,87252,64205,82635,\\\\\n&\\qquad 78360,59892,43533,32095).\n\\end{aligned}\n$$\n均匀态的分子分别是 21 和 64680。绝对偏差和分别为 $38/168=19/84$ 与 $117990/517440=3933/17248$，补全 [@exact-decrease] 使用的计算。\n::: {.proposition #sibling-orders title=\"同一见证的全部阶数\" mathesis=\"collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s3\" status=\"written-proof\" proof=\"pf-sibling-orders\" doi=\"10.5281/zenodo.23884885\" source=\"Proposition 1\" request=\"https://github.com/the-omega-institute/trureturing-requests/issues/252\"}\n对上述 $\\rho,\\Phi$，保真度候选量\n\n$$\nA_t^F(\\sigma)=\\frac{(\\operatorname{Tr}\\sqrt{\\sigma_t})^2-1}{t}\n$$\n\n在每个整数 $t=1,\\ldots,8$ 都严格上升。迹距离候选量在 $t=1,\\ldots,6,8$ 严格上升，在 $t=7$ 严格下降。\n:::\n\n::: {.proof #pf-sibling-orders}\n将上面的二项式约化公式用于输入与输出。下表中变化量均为输出减输入；最后一列给出 $10^6\\Delta A_t^F$ 的整数下界，全部为正。\n\n| $t$ | $\\Delta A_t$ | $10^6\\Delta A_t^F\\geq$ |\n|---|---|---|\n| 1 | $19/784$ | 3663 |\n| 2 | $4275/120736$ | 8574 |\n| 3 | $2831/75460$ | 13085 |\n| 4 | $4959/241472$ | 18296 |\n| 5 | $741/75460$ | 26268 |\n| 6 | $19/2464$ | 38910 |\n| 7 | $-95/90552$ | 62258 |\n| 8 | $3889/17248$ | 365375 |\n\n迹距离一列只用有理数运算。对保真度，令 $s=10^{15}$，对每个约化概率 $p$ 定义 $n(p)=\\lfloor\\sqrt{\\lfloor s^2p\\rfloor}\\rfloor$。因为 $n(p)^2\\leq s^2p<(n(p)+1)^2$，所以\n\n$$\n\\frac{n(p)}s\\leq\\sqrt p<\\frac{n(p)+1}s.\n$$\n\n逐项相加得到非负界 $L_\\sigma\\leq\\operatorname{Tr}\\sqrt{\\sigma_t}<U_\\sigma$。平方保持次序，故\n\n$$\n\\Delta A_t^F\\geq\n\\frac{L_{\\Phi(\\rho)}^2-U_\\rho^2}{t}.\n$$\n\n表中整数是这些有理下界乘以 $10^6$ 后向下取整，而不是真实变化量的四舍五入近似。原稿 Proposition 1、Table 1 及精确 `siblings.json` 证书给出了有限求值。上述步骤指定每个包围区间与符号，不需要浮点假设。\n:::\n\n## 边界情形与范围 {#boundaries}\n\n若 $\\Phi(\\rho)=\\sum_iw_iU_i\\rho U_i^\\dagger$ 是旋转的概率混合，$w_i\\geq0$，$\\sum_iw_i=1$，偏迹将集体旋转变成保留空间上的旋转 $V_i$，因此\n\n$$\n\\begin{aligned}\n&[\\Phi(\\rho)]_t-\\frac{I}{t+1}\\\\\n&\\qquad=\\sum_iw_i V_i\\left(\\rho_t-\\frac{I}{t+1}\\right)V_i^\\dagger.\n\\end{aligned}\n$$\n\n迹范数的凸性及酉不变性给出 $A_t(\\Phi(\\rho))\\geq A_t(\\rho)$。本例出现相反方向，故其信道不属于这个子类。\n\n完整阶数 $t=N$ 时，协变性使 $\\Phi(I/(N+1))$ 旋转不变。不可约性使其为标量矩阵，保迹性再确定为 $I/(N+1)$。对厄米矩阵 $X=X_+-X_-$，其中 $X_\\pm\\geq0$，正性与保迹性给出\n\n$$\n\\|\\Phi(X)\\|_1\\leq\\operatorname{Tr}\\Phi(X_+)+\\operatorname{Tr}\\Phi(X_-)\n=\\|X\\|_1.\n$$\n\n取 $X=\\rho-I/(N+1)$ 即得完整阶数的单调性。这两段论证来自原稿第 4 节，都不保证任意约化阶数的单调性。本反例满足 $t=7>N/2=4$，且输入为混合态。受限的混合态问题、纯输入问题以及最小自旋与阶数，都没有被本例解决。\n",
          "environments": [
            {
              "id": "universal-refutation",
              "kind": "theorem",
              "attrs": {
                "title": "普遍单调性为假",
                "mathesis": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1",
                "lean": "D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result"
              },
              "lean": [
                "D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result"
              ]
            },
            {
              "id": "",
              "kind": "proof",
              "attrs": {},
              "lean": []
            },
            {
              "id": "exact-decrease",
              "kind": "theorem",
              "attrs": {
                "title": "自旋四见证的精确下降",
                "mathesis": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1",
                "status": "written-proof",
                "proof": "pf-exact-decrease",
                "doi": "10.5281/zenodo.23884885",
                "source": "Theorem 1",
                "request": "https://github.com/the-omega-institute/trureturing-requests/issues/250"
              },
              "lean": []
            },
            {
              "id": "pf-exact-decrease",
              "kind": "proof",
              "attrs": {},
              "lean": []
            },
            {
              "id": "quadrupole-normalization",
              "kind": "lemma",
              "attrs": {
                "title": "一般自旋的四极归一化",
                "mathesis": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s2",
                "status": "written-proof",
                "proof": "pf-quadrupole-normalization",
                "doi": "10.5281/zenodo.23884885",
                "source": "Lemma 1",
                "request": "https://github.com/the-omega-institute/trureturing-requests/issues/251"
              },
              "lean": []
            },
            {
              "id": "pf-quadrupole-normalization",
              "kind": "proof",
              "attrs": {},
              "lean": []
            },
            {
              "id": "sibling-orders",
              "kind": "proposition",
              "attrs": {
                "title": "同一见证的全部阶数",
                "mathesis": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s3",
                "status": "written-proof",
                "proof": "pf-sibling-orders",
                "doi": "10.5281/zenodo.23884885",
                "source": "Proposition 1",
                "request": "https://github.com/the-omega-institute/trureturing-requests/issues/252"
              },
              "lean": []
            },
            {
              "id": "pf-sibling-orders",
              "kind": "proof",
              "attrs": {},
              "lean": []
            }
          ]
        }
      ],
      "mapping": {
        "book": "denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance",
        "pending_claims": [],
        "results": {
          "universal-refutation": {
            "claim": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1",
            "gids": [
              "D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result"
            ],
            "comparison_verdict": "same",
            "compared_public_gid": "D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result",
            "comparison_commit": "8a24ea4e79de962725aab9d9b49cc605fcc211d8"
          },
          "exact-decrease": {
            "claim": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s1",
            "gids": [],
            "comparison_verdict": "variant",
            "compared_public_gid": "D5/S3/Quantum/Measurement/AnticoherenceTraceDistanceRefutation.result",
            "comparison_commit": "8a24ea4e79de962725aab9d9b49cc605fcc211d8",
            "formalization_request": {
              "label": "Theorem 1 — exact normalized decrease",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/250"
            }
          },
          "quadrupole-normalization": {
            "claim": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s2",
            "gids": [],
            "comparison_verdict": "none",
            "compared_public_gid": null,
            "comparison_commit": "8a24ea4e79de962725aab9d9b49cc605fcc211d8",
            "formalization_request": {
              "label": "Lemma 1 — general quadrupole normalization",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/251"
            }
          },
          "sibling-orders": {
            "claim": "collected:denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance:4:s3",
            "gids": [],
            "comparison_verdict": "none",
            "compared_public_gid": null,
            "comparison_commit": "8a24ea4e79de962725aab9d9b49cc605fcc211d8",
            "formalization_request": {
              "label": "Proposition 1 — all-order signs",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/252"
            }
          }
        },
        "stage": "complete",
        "titles": {
          "en": "Refuting the trace-distance case of axiom (T4) of Denis, Lacaille, Martin and Serrano-Ensástiga",
          "zh": "Refuting the trace-distance case of axiom (T4) of Denis, Lacaille, Martin and Serrano-Ensástiga"
        },
        "version": 4,
        "work": "denis-lacaille-martin-serrano-ensastiga-2026-anticoherence-trace-distance"
      },
      "mapping_blob": "76908957d69dbc0ec812c60233fb84160837721e",
      "mapping_sha256": "3444d28357cf8a2b13f15e4e6f4530c063f9b2a28409f9dd275e3dde0f1b7321"
    },
    {
      "repository": "mathesis-papers/mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy",
      "commit": "4b362cc2005179aa7ea19dd8fc446679eadbe990",
      "work": "mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy",
      "files": [
        {
          "path": "books/mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy/en/README.md",
          "blob": "619301ad4f21e06a8c3685670494dea31c36ebb2",
          "sha256": "86864f093cb14dd2ccff62a24ae30360edcad5470bbde2cb0db3a0f6aa29e4ca",
          "text": "# How a ring of bubbles becomes a counting problem\n\nArrange ten numbered seats in a circle. Put markers on some seats, leaving at least five steps clockwise between consecutive markers. Finally label each marker $X$, worth $+1$, or $Y$, worth $-1$. How many arrangements have total score zero?\n\nSource paper: Haobo Ma and Wenlin Zhang, [Zero-mode corrections and closed bubble counts in Mukherjee et al. (2021, Sec. III, p. 7, third paragraph): extending Hoshino (2007) and Brown–Hoshino (2008)](https://doi.org/10.5281/zenodo.24210281), version 3. Manuscript references in this reading refer to this version.\n\nThe empty arrangement contributes one. A single marker scores either $+1$ or $-1$. Two markers must be exactly five steps apart: there are five position sets, $\\{1,6\\},\\ldots,\\{5,10\\}$. Each allows two zero-score labels, $XY$ and $YX$. The answer is therefore $1+5\\times2=11$. The numbers on the seats matter: rotating an arrangement to different numbered positions produces another arrangement.\n\nThis puzzle opens the version 3 paper by Haobo Ma and Wenlin Zhang, *Zero-mode corrections and closed bubble counts in Mukherjee et al. (2021, Sec. III, p. 7, third paragraph): extending Hoshino (2007) and Brown–Hoshino (2008)*. Haobo Ma is affiliated with ChronoAI Pte Ltd, Singapore; Wenlin Zhang with the National University of Singapore and ChronoAI Pte Ltd, Singapore. This explanation follows their public CC-BY-4.0 paper, preserving its authors, results and scope.\n\n## From seats to a spin chain\n\nIn the 2021 model of Mukherjee, Banerjee, Sengupta and Sen, each position on a ring carries a spin pointing up or down. A background of down spins can contain a three-site structure called a bubble. Around centre $j$, its two local patterns are\n\n$$\n X_{1,j}=\\uparrow\\downarrow\\uparrow,\n \\qquad X_{2,j}=\\downarrow\\uparrow\\downarrow.\n$$\n\nThe three sites are $j-1,j,j+1$. Protective down spins on either side require consecutive bubble centres to be at least five steps apart. This is exactly the spacing rule of the seat puzzle. The linear operator describing energy is called the Hamiltonian. Here $H_3$ exchanges $X_1$ and $X_2$ at each bubble. Consequently the sum and difference\n\n$$\n\\begin{gathered}\nX_j=(X_{1,j}+X_{2,j})/\\sqrt2,\\\\\nY_j=(X_{1,j}-X_{2,j})/\\sqrt2.\n\\end{gathered}\n$$\n\nhave energies $+1$ and $-1$. A superposition is a linear combination of quantum states, rather than a random choice of a picture. With sufficiently separated centres, each bubble contributes its own energy independently. Total energy is the score in our puzzle.\n\nFixing the centres gives a space spanned by all their $X_1/X_2$ choices, preserved by the Hamiltonian: a fragment. Different centre sets have disjoint computational-basis supports. An isolated up spin identifies an $X_2$ centre; a pair of up spins two sites apart identifies an $X_1$ centre. Thus the count does describe independent eigenstates inside the bubble space. This physical identification needs an argument about the local operator; the combinatorial theorem does not describe the entire spin-chain spectrum.\n\nThe film follows the ten-seat example and the idea of marking one centre.\n\n::: {.film src=\"001-marked-gaps\"}\nNumbered rings, gaps and positive or negative labels explain the closed count. The film focuses on the main formula and keeps the bubble space distinct from the full system.\n:::\n\n## Why mark a centre on a circle?\n\nSuppose a ring has $L$ numbered positions and $n>0$ centres. Mark one centre and record the clockwise gaps $d_1,\\ldots,d_n$ starting there. Each gap is at least five and their sum is $L$. A singleton is included: its one gap goes all the way around the ring and has length $L$. In particular, $5n\\leq L$.\n\nSubtract four from every gap. The positive integers $r_i=d_i-4$ satisfy\n\n$$\n r_1+\\cdots+r_n=L-4n,\\qquad r_i\\geq1.\n$$\n\nSuch an ordered splitting is called a positive composition. Line up $L-4n$ dots and choose $n-1$ cuts from the $L-4n-1$ spaces between them. There are $\\binom{L-4n-1}{n-1}$ choices. Here $\\binom ab$ means the number of ways to select $b$ objects from $a$ objects.\n\nThe marked centre has $L$ possible positions. Conversely, a starting position and the ordered gaps uniquely reconstruct the centres. Every unmarked placement has exactly $n$ possible marked centres, giving\n\n$$\n A_{L,n}=\\frac Ln\\binom{L-4n-1}{n-1}.\n$$\n\nThis remains true for rotationally symmetric arrangements. We divide by the number of centres that can be marked, rather than by a symmetry group: the sites remain numbered.\n\nAfter placing the centres, $k$ labels $X$ and $n-k$ labels $Y$ give energy $2k-n$. Solving for $k$ gives $(n+E)/2$. If this is not an integer between zero and $n$, no labelling works. Otherwise there are $\\binom n{(n+E)/2}$ choices.\n::: {.theorem #closed-count title=\"Marked-gap enumeration (source Theorem 1)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s1\" lean=\"D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result\"}\nFor every integer $L\\geq5$ and every integer $E$, let $D_L(E)$ count $X/Y$-labelled arrangements on the numbered ring with centre gaps at least five and total energy $E$, including the empty arrangement. Then\n\n$$\n\\begin{aligned}\nD_L(E)&=\\mathbf1_{E=0}\\\\\n&\\quad+\\sum_{n=1}^{\\lfloor L/5\\rfloor}\n\\frac Ln\\binom{L-4n-1}{n-1}b_n(E),\n\\end{aligned}\n$$\n\nwhere $b_n(E)=\\binom n{(n+E)/2}$ if $|E|\\leq n$ and $n+E$ is even, and is zero otherwise. The indicator $\\mathbf1_{E=0}$ is one at zero energy and zero elsewhere.\n:::\n\n::: proof\nThe marked-gap correspondence is a bijection: every marked placement gives exactly one starting position and one positive composition, and conversely. Hence $nA_{L,n}=L\\binom{L-4n-1}{n-1}$, so division is exact. Equivalently, $A_{L,n}=\\frac L{L-4n}\\binom{L-4n}{n}$; both denominators are positive in the summation range. Multiply each placement count by its label count, sum over $n$, and add the empty arrangement. The cited Lean theorem checks this combinatorial enumeration using the exact natural-number quotient.\n:::\n\nFor example, at $L=16,E=0$, only the empty arrangement and two-centre sets contribute. Since $A_{16,2}=8\\binom71=56$ and each set has two zero-score labellings, $D_{16}(0)=113$. The following table is from the paper. Interchanging $X$ and $Y$ gives the negative-energy counts.\n\n| $L\\backslash E$ | $0$ | $1$ | $2$ | $3$ | $4$ |\n|---|---:|---:|---:|---:|---:|\n| 16 | 113 | 64 | 56 | 16 | 0 |\n| 18 | 163 | 198 | 81 | 60 | 0 |\n| 20 | 251 | 440 | 130 | 140 | 5 |\n\nFor instance, 56 at $L=16,E=2$ counts the bubble space; the original paper's full-spectrum count is 57. Having a closed formula for a subspace can still leave other states uncounted.\n\n## What else does the mechanism explain?\n\nThe following remarks state the corresponding results of Ma and Zhang's paper and explain their written arguments. They go beyond the statement of the Lean theorem above.\n::: {.remark #general-spacing title=\"Arbitrary minimum gap (source Corollary 2)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s2\"}\nFor integers $s\\geq2,L\\geq s$, replacing the minimum gap by $s$ gives, for every $E\\in\\mathbb Z$,\n\n$$\n\\begin{gathered}\nD^{(s)}_L(E)=\\mathbf1_{E=0}\\\\\n{}+\\sum_{n=1}^{\\lfloor L/s\\rfloor}\n\\frac Ln\\binom{L-(s-1)n-1}{n-1}b_n(E).\n\\end{gathered}\n$$\n\nSubtract $s-1$ from each gap; the remaining bijection and label count are unchanged. The unlabelled ordinary-spacing coefficient is Kaplansky's classical result; this is its version with positive and negative labels.\n:::\n\nFull packing is particularly simple. If $L=5q$ and there are $q$ centres, every gap must equal five. The centre sets are precisely the five residue classes modulo five.\n::: {.remark #packing-bound title=\"Full packing and growth near zero (source Corollary 3)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s3\"}\nFor $q\\geq1$ and $0\\leq k\\leq q$,\n\n$$\n D_{5q}(2k-q)\\geq5\\binom qk.\n$$\n\nFor integers $m\\geq1$, $D_{10m}(0)\\geq5\\binom{2m}m\\geq5\\,4^m/(2m+1)$. More generally, for integer $h$ with $|h|\\leq m/4$ and $\\delta\\in\\{0,1\\}$,\n\n$$\n D_{10m}(2h+\\delta)\\geq\n \\frac{5\\,4^m}{2m+1}\\exp(-4h^2/m).\n$$\n\nThe first inequality counts only the five full packings. The central binomial coefficient is at least the average of the $2m+1$ coefficients, whose sum is $4^m$. The ratio at distance $|h|$ from the centre is $\\prod_{j=1}^{|h|}(m-j+1)/(m+j)$, at least $\\exp(-4h^2/m)$ in the stated window. For odd energy, deleting one centre from a full packing gives $10m$ distinct centre sets, contributing $10m\\binom{2m-1}{m+h}=5(m-h)\\binom{2m}{m+h}$. This explains exponential growth near zero for both energy parities. The 2021 paper already gives the full-packing argument for even $q$; this result makes the two-parity window precise.\n:::\n::: {.remark #printed-bound title=\"Correcting the positive-exponent bound (source Proposition 4)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s4\"}\nThe expression printed in the 2021 source's Eq. (3.7),\n\n$$\n R(q,k)=5\\,2^q\\sqrt{\\frac2{\\pi q}}\n \\exp\\!\\left(2q(k/q-1/2)^2\\right),\n$$\n\nis not a lower bound for $D_{5q}(2k-q)$ throughout its claimed energy range. Take $q=20,k=19$, so $L=100,E=18$. Only $n=18,20$ contribute, giving exactly\n\n$$\n\\begin{aligned}\nD_{100}(18)&=\\frac{100}{18}\\binom{27}{17}+5\\binom{20}{19}\\\\\n&=46\\,868\\,350.\n\\end{aligned}\n$$\n\nSince $\\pi<4$ and $e>2$, $R(20,19)>5\\,2^{28}/7>46\\,868\\,350$, contradicting the lower-bound requirement. The exact binomial bound above is a valid replacement. This correction retains the conclusion of exponential growth near zero; it does not invalidate the bubble construction.\n:::\n\n## A staggered field: two meanings of zero\n\nNow restrict to the even chain lengths of the physical model. Apply opposite fields on odd and even sites, and write\n\n$$\n H_\\Delta=H_3+\\frac\\Delta2 H_s,\\qquad\n H_s=\\sum_j(-1)^j\\sigma_j^z.\n$$\n\nThe field strength $\\Delta$ is any real number. A zero mode is a state sent to zero by an operator: an eigenstate with energy zero. Having some zero modes at every field strength differs from having the same states annihilated separately by $H_3$ and $H_s$. The former states may change direction as the field changes; the latter must work for both operators at once.\n\nA centre set is balanced when it has equally many odd and even centres. Suppose it has $2r$ centres. The field changes each independent bubble's two energies to $\\pm\\sqrt{1+9\\Delta^2/4}$, while balance cancels the overall shift. Choosing $r$ positive and $r$ negative energies still gives zero.\n::: {.remark #balanced-count title=\"Balanced placements and their zero modes (source Corollary 5)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s5\"}\nFor even $L$, let $B_{L,r}$ count admissible centre sets with $r$ odd and $r$ even centres. For $r\\geq1$,\n\n$$\n\\begin{gathered}\nB_{L,r}=\\frac L2\\sum_{k=1}^r\\frac{c_{L,r,k}}k,\\\\\nc_{L,r,k}=\\binom{r-1}{k-1}^{\\!2}\n\\binom{L/2-4r+k-1}{2r-1}.\n\\end{gathered}\n$$\n\nA binomial coefficient is zero if its upper index is negative or smaller than its lower index. Including the vacuum, balanced fragments contribute\n\n$$\n Z_L^{\\mathrm{bal}}=1+\\sum_{r=1}^{\\lfloor L/10\\rfloor}B_{L,r}\\binom{2r}r\n$$\n\nzero modes at every real field strength. In particular, $Z_{16}^{\\mathrm{bal}}=65,Z_{18}^{\\mathrm{bal}}=91,Z_{20}^{\\mathrm{bal}}=151$. These are contributions to the full system, rather than its complete zero-mode count.\n\nTo count placements, also record the cyclic word of centre parities. If there are $k$ runs of each parity, the $2k$ parity-changing gaps are odd and at least five; the remaining gaps are even and at least six. Remove their minimum total length $12r-2k$, then distribute the remaining length in pairs among $2r$ gaps. Counting these distributions and removing the centre and run marks gives the formula. Multiplication by $\\binom{2r}r$ gives the zero-mode contribution.\n:::\n::: {.remark #catalan-kernel title=\"Catalan simultaneous kernels (source Corollary 6)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s6\"}\nIn a balanced fragment with $2r$ centres, the dimension of $\\ker H_3\\cap\\ker H_s$ is\n\n$$\n C_r=\\binom{2r}r-\\binom{2r}{r+1}\n =\\frac1{r+1}\\binom{2r}r.\n$$\n\nThis is the Catalan number. The bubble space therefore has exactly $1+\\sum_{r\\geq1}B_{L,r}C_r$ simultaneous zero modes; only feasible $r$ contribute. The per-fragment values at $2r=0,2,4,6,8,10,12$ are $1,1,2,5,14,42,132$.\n\nThe difference counts the kernel of a linear map that moves one step upwards. A local change of basis gives $H_3=2J_x,H_s=6J_z+dI$, where $d=n_{\\mathrm{odd}}-n_{\\mathrm{even}}$ and $J_x,J_y,J_z$ are total-spin operators of the two-state bubbles. Balance means $d=0$. The weight-zero space has equally many positive and negative labels and dimension $\\binom{2r}r$; the weight-one space has dimension $\\binom{2r}{r+1}$. The raising operator $J_+=J_x+iJ_y$ maps the former onto the latter, so its kernel has their dimension difference.\n\nWhy is it onto? Its adjoint $J_-$ satisfies $\\|J_-w\\|^2=\\|J_+w\\|^2+2\\|w\\|^2$ on weight one, making that adjoint injective. The commutator relations identify this kernel on weight zero with the simultaneous kernel of $J_x,J_z$. When $d\\ne0$, the same relations would force both $J_zv=0$ and $J_zv=-dv/6$, ruling out nonzero simultaneous zero vectors. Different placements have disjoint supports, so dimensions add. This is a different question from the $\\binom{2r}r$ zero modes present at each field strength.\n:::\n\n## Imbalance still permits special-field zero modes\n\nMore odd centres than even centres, or vice versa, produces an overall energy shift. At a typical field strength, it cannot cancel the sum of local energies. At certain exact field strengths, cancellation is possible.\n::: {.remark #field-resonance title=\"Field spectrum and resonant exceptions (source Corollary 7)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s7\"}\nA fragment with $n$ centres and imbalance $d=n_{\\mathrm{odd}}-n_{\\mathrm{even}}$ has eigenvalues\n\n$$\n\\begin{aligned}\nE_{n,d,k}(\\Delta)&=\\frac{\\sqrt{4+9\\Delta^2}}2(2k-n)\\\\\n&\\quad+\\frac\\Delta2d,\\qquad0\\leq k\\leq n,\n\\end{aligned}\n$$\n\nwith label multiplicities $\\binom nk$. For $\\Delta\\ne0,d\\ne0$, there is a zero mode precisely when some allowed $s=2k-n\\ne0$ satisfies\n\n$$\n\\begin{gathered}\nd^2>9s^2,\\\\\n\\Delta^2=\\frac{4s^2}{d^2-9s^2},\\qquad s\\Delta d<0.\n\\end{gathered}\n$$\n\nThe spectrum comes from summing independent two-state operators. Set the energy to zero and square to obtain the first two conditions; retain the sign condition to remove the extraneous solutions introduced by squaring.\n\nTake $L=48$ and centres $1,7,13,19,25,31,37,43$. Every cyclic gap is six and every centre is odd, so $n=d=8$. At $\\Delta=2/\\sqrt7$, the local energy magnitude is $4/\\sqrt7$ and the scalar shift is $8/\\sqrt7$. Three positive and five negative local choices sum to $-8/\\sqrt7$, cancelling the shift. There are $\\binom83=56$ such zero modes.\n\nThis corrects the unrestricted statement in the source's Section VI.A that imbalanced fragments lose their zero modes at any nonzero field. At fixed length only finitely many field strengths are exceptional; its small-chain tables remain compatible. This example does not produce simultaneous zero modes in an imbalanced fragment.\n:::\n\n## Two physical boundaries: an extra state and a missing phase\n::: {.remark #nonexhaustion title=\"Non-bubble states on fourteen sites (source Corollary 8)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s8\"}\nAt $L=14$, $H_3$ has at least 36 independent eigenstates at each of $E=2$ and $E=-2$, whereas the bubble space has exactly 35 at each energy.\n\nThe count gives $D_{14}(\\pm2)=7\\binom51=35$. The additional states use the 2021 authors' own dispersive construction. Let $u_j$ have up spins at $j,j+3$ and $v_j$ at $j,j+2,j+4$, with indices modulo 14. The 28 basis states are distinct, and the local action gives $H_3u_j=v_{j-1}+v_j,H_3v_j=u_j+u_{j+1}$. Thus $\\sum_j(u_j+v_j)$ and $\\sum_j(u_j-v_j)$ have energies $2,-2$ respectively.\n\nThese patterns cannot be assembled from separated bubbles, so the states are orthogonal to every bubble state. Each energy gains at least one independent direction. This refutes the literal conjecture of endpoint exhaustion at all lengths; it neither proves that fourteen is the smallest counterexample nor decides exhaustion for even $L\\geq16$.\n:::\n::: {.remark #bubble-dynamics title=\"Evolution phase and magnetization offset (source Corollary 9)\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s9\"}\nStarting from a single $X_{1,j}$ in an even chain, for every real $t$,\n\n$$\n\\begin{gathered}\n\\begin{aligned}\ne^{-itH_3}|X_{1,j}\\rangle\n&=\\cos t\\,|X_{1,j}\\rangle\\\\\n&\\quad-i\\sin t\\,|X_{2,j}\\rangle,\n\\end{aligned}\\\\\nM_s(t)=(-1)^{j+1}(1+3\\cos2t).\n\\end{gathered}\n$$\n\nFor a bubble Fock product state with $n$ centres and initial signs $\\eta_j\\in\\{1,-1\\}$, evolution is $\\bigotimes_j e^{-it\\tau_j^x}|\\eta_j\\rangle$ and\n\n$$\n M_s(t)=-\\sum_j(-1)^j(1+3\\eta_j\\cos2t).\n$$\n\nHere a Fock state initially chooses a definite $X_1$ or $X_2$ at each bubble, with $\\eta=+1$ for $X_1$, and $M_s$ is the expectation of staggered magnetization. Since $(\\tau^x)^2=I$, the exponential is $I\\cos t-i\\tau^x\\sin t$; its relative phase $-i$ is essential. The two patterns have magnetizations $-4(-1)^j$ and $2(-1)^j$. Weighting them by $\\cos^2t,\\sin^2t$ produces the constant offset one and the cosine coefficient three. The all-down background has zero staggered magnetization on an even chain.\n\nThis restores the relative phase in the source's Eq. (7.1) and the constant term in Eq. (7.4). The period $\\pi$ of the stated diagonal observables is unchanged.\n:::\n\n## Where the result comes from, and where to go next\n\nThe placement formula has an earlier history. Kaplansky gave the classical circular-spacing coefficient in 1943, as explicitly credited by Guo. Hoshino's 2007 thesis and the paper of Brown–Hoshino, online in 2008 and printed in 2009, give the independence polynomial of a cycle power. An independent set is a set of vertices with no conflicting pair. In $C_L^4$, positions at circular distance at most four conflict, so its independent sets encode precisely our centre placements. Replace the variable for one centre by $z+z^{-1}$ and extract the coefficient of $z^E$: this gives $D_L(E)=[z^E]I(C_L^4,z+z^{-1})$. Kong's OEIS A058368 already records the unlabelled total in 2003.\n\nMa and Zhang connect this established enumeration to the energy-resolved question posed in 2021, supply another proof through marked gaps, and develop the parity refinement, Catalan dimensions and explicit corrections. The 2021 source already contains the local fragments, full-packing idea, balanced-fragment binomial count and dispersive states used at fourteen sites. Attribution belongs to these individual mathematical contributions.\n\nThe academic presentation develops the same route through the model, bijection, exact conclusions and limits, retaining derivations in its speaker notes.\n\n::: {.slides src=\"bubble-seminar\"}\nAligned Chinese and English academic Beamer editions with speaker notes.\n:::\n\nThe cited [Lean counting declaration](lean:D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result) concerns finite centre sets and their $X$ subsets. It covers all $L\\geq5,E\\in\\mathbb Z$, including odd lengths, the vacuum, negative energies and forbidden parity cases. The physical source uses even lengths. That declaration does not assert the Hamiltonian identification, full spectrum, field resonance or time evolution. Formalization of the eight further results is coordinated through the shared requests for [arbitrary gaps](https://github.com/the-omega-institute/trureturing-requests/issues/68), [near-zero bounds](https://github.com/the-omega-institute/trureturing-requests/issues/69), [printed-bound correction](https://github.com/the-omega-institute/trureturing-requests/issues/70), [balanced counts](https://github.com/the-omega-institute/trureturing-requests/issues/71), [Catalan dimensions](https://github.com/the-omega-institute/trureturing-requests/issues/72), [field resonance](https://github.com/the-omega-institute/trureturing-requests/issues/73), [fourteen-site nonexhaustion](https://github.com/the-omega-institute/trureturing-requests/issues/74) and [bubble dynamics](https://github.com/the-omega-institute/trureturing-requests/issues/75). To contribute, choose a specific mathematical step—for example, the parity-refined placement count or the Catalan kernel formula—and follow the [contribution guide](https://github.com/the-omega-institute/trureturing/blob/dev/docs/CONTRIBUTING.md).\n\nThe counting formula does not decide the growth of non-bubble integer-energy states, volume-law entanglement, non-bubble dynamics, higher-dimensional models or Floquet realizations. A purely bijective solution for general-step separation is outside its scope too. A useful question to carry forward is: which other physical fragments can first be turned into a countable circular-gap object?\n\n## Reading sources\n\n- Haobo Ma and Wenlin Zhang, this paper's [public version 3 record](https://mathesis-omega-research.apps.chrono-ai.fun/papers/mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy?version=3), Sections 1–4 and the source-coverage table, CC-BY-4.0.\n- Bhaskar Mukherjee, Debasish Banerjee, K. Sengupta and Arnab Sen, *Minimal model for Hilbert space fragmentation with local constraints*, Phys. Rev. B 104, 155117 (2021), [DOI](https://doi.org/10.1103/PhysRevB.104.155117). Page and equation references follow [arXiv:2106.14897v3](https://arxiv.org/abs/2106.14897v3).\n- R. Hoshino, *Independence Polynomials of Circulant Graphs*, 2007, [thesis](https://www.mscs.dal.ca/~hoshino/mythesis.pdf), Theorem 2.3, pp. 12–14.\n- J. Brown and R. Hoshino, *Independence polynomials of circulants with an application to music*, Discrete Mathematics 309, 2292–2304 (2009; online 2008), [DOI](https://doi.org/10.1016/j.disc.2008.05.003), Theorem 3.3.\n- V. J. W. Guo, *A new proof of a theorem of Mansour and Sun*, [DOI](https://doi.org/10.1016/j.ejc.2007.11.024), p. 1 credits Kaplansky (1943); Y. Kong, [OEIS A058368](https://oeis.org/A058368), first recorded in 2003.\n",
          "environments": [
            {
              "id": "",
              "kind": "film",
              "attrs": {
                "src": "001-marked-gaps"
              },
              "lean": []
            },
            {
              "id": "closed-count",
              "kind": "theorem",
              "attrs": {
                "title": "Marked-gap enumeration (source Theorem 1)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s1",
                "lean": "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result"
              },
              "lean": [
                "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result"
              ]
            },
            {
              "id": "",
              "kind": "proof",
              "attrs": {},
              "lean": []
            },
            {
              "id": "general-spacing",
              "kind": "remark",
              "attrs": {
                "title": "Arbitrary minimum gap (source Corollary 2)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s2"
              },
              "lean": []
            },
            {
              "id": "packing-bound",
              "kind": "remark",
              "attrs": {
                "title": "Full packing and growth near zero (source Corollary 3)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s3"
              },
              "lean": []
            },
            {
              "id": "printed-bound",
              "kind": "remark",
              "attrs": {
                "title": "Correcting the positive-exponent bound (source Proposition 4)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s4"
              },
              "lean": []
            },
            {
              "id": "balanced-count",
              "kind": "remark",
              "attrs": {
                "title": "Balanced placements and their zero modes (source Corollary 5)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s5"
              },
              "lean": []
            },
            {
              "id": "catalan-kernel",
              "kind": "remark",
              "attrs": {
                "title": "Catalan simultaneous kernels (source Corollary 6)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s6"
              },
              "lean": []
            },
            {
              "id": "field-resonance",
              "kind": "remark",
              "attrs": {
                "title": "Field spectrum and resonant exceptions (source Corollary 7)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s7"
              },
              "lean": []
            },
            {
              "id": "nonexhaustion",
              "kind": "remark",
              "attrs": {
                "title": "Non-bubble states on fourteen sites (source Corollary 8)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s8"
              },
              "lean": []
            },
            {
              "id": "bubble-dynamics",
              "kind": "remark",
              "attrs": {
                "title": "Evolution phase and magnetization offset (source Corollary 9)",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s9"
              },
              "lean": []
            },
            {
              "id": "",
              "kind": "slides",
              "attrs": {
                "src": "bubble-seminar"
              },
              "lean": []
            }
          ]
        },
        {
          "path": "books/mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy/en/SUMMARY.md",
          "blob": "0cb56caa68a7464f0e847fa38a53915c26131f4c",
          "sha256": "5b6e09e94c95ee69cdc1cdf4b8c8a00ed10601f022ada9ba821578c8dc445bc4",
          "text": "# Summary\n\n[How a ring of bubbles becomes a counting problem](README.md)\n",
          "environments": []
        },
        {
          "path": "books/mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy/zh/README.md",
          "blob": "b12a375ade8a671ee70f63c2672eccc54e72a920",
          "sha256": "0424ceee577f5301f3103911ccb82ced68f485cdc073ba937b87b5979ebed65e",
          "text": "# 一圈泡如何变成一道计数题\n\n把十个编号座位排成一圈。你要在一些座位上放标记，但相邻两个标记沿圆周的间距至少为五。最后，每个标记再选一种标签：$X$ 记 $+1$ 分，$Y$ 记 $-1$ 分。总分为零的摆法有多少？\n\n本文依据 Haobo Ma、Wenlin Zhang 的论文 [Zero-mode corrections and closed bubble counts in Mukherjee et al. (2021, Sec. III, p. 7, third paragraph): extending Hoshino (2007) and Brown–Hoshino (2008)](https://doi.org/10.5281/zenodo.24210281)第 3 版。下文的原文定理和章节编号均指这一版本。\n\n先不放标记，有一种零分摆法。只放一个标记，得分只能为 $+1$ 或 $-1$。放两个标记时，它们必须正好相隔五个座位，共有五组位置：$\\{1,6\\},\\ldots,\\{5,10\\}$。每组有 $XY$、$YX$ 两种零分标签。因此答案是 $1+5\\times2=11$。编号很重要：旋转后落在不同座位上的摆法分别计数。\n\n这个小问题是 Haobo Ma 与 Wenlin Zhang 的第三版论文的入口。论文原题为 *Zero-mode corrections and closed bubble counts in Mukherjee et al. (2021, Sec. III, p. 7, third paragraph): extending Hoshino (2007) and Brown–Hoshino (2008)*。Haobo Ma 的机构为 ChronoAI Pte Ltd, Singapore；Wenlin Zhang 的机构为 National University of Singapore 与 ChronoAI Pte Ltd, Singapore。本解说依照这篇公开的 CC-BY-4.0 论文，保留其作者、结果和适用范围。\n\n## 从座位到自旋链\n\n在 Mukherjee、Banerjee、Sengupta、Sen 的 2021 年模型中，圆周上的每个位置是一枚可以朝上或朝下的自旋。全朝下的背景中，可以嵌入三格的小结构，称为泡。以 $j$ 为中心，两种局部图案是\n\n$$\n X_{1,j}=\\uparrow\\downarrow\\uparrow,\n \\qquad X_{2,j}=\\downarrow\\uparrow\\downarrow.\n$$\n\n这里三格依次是 $j-1,j,j+1$。两边还各需保护性的朝下自旋；连续泡的中心间距至少为五，正是前面座位题的规则。控制量子系统能量的线性算子叫哈密顿量。原模型的 $H_3$ 在每个泡中交换 $X_1$ 与 $X_2$。所以“加起来”和“减起来”的两种叠加\n\n$$\n\\begin{gathered}\nX_j=(X_{1,j}+X_{2,j})/\\sqrt2,\\\\\nY_j=(X_{1,j}-X_{2,j})/\\sqrt2.\n\\end{gathered}\n$$\n\n分别有能量 $+1$ 和 $-1$。叠加是量子态的线性组合，不是随机选择一张图案。若中心足够分开，每个泡独立贡献自己的能量，于是总能量就是前面的总分。\n\n固定一组中心，所有 $X_1/X_2$ 组合张成一个互不混出的空间，称为一个片段。不同中心组的基态图案支持互不重叠：孤立的上自旋指明一个 $X_2$ 中心，距离为二的一对上自旋指明一个 $X_1$ 中心。因此这些计数确实给出泡空间内独立本征态的数目。这个物理对应需要局部算子的书面论证；下文的组合计数本身不包含全部自旋链的谱。\n\n影片沿着十座位例子与“标记一个中心”的思路解释主要机制。\n\n::: {.film src=\"001-marked-gaps\"}\n从编号圆环、间距和正负标签，看懂闭式计数为何成立。影片集中讲主公式，不把泡空间等同于整个系统。\n:::\n\n## 为什么在圆上先做一个标记\n\n设圆周有 $L$ 个编号位置，放了 $n>0$ 个中心。从其中一个做了标记的中心出发，顺时针记下所有间距 $d_1,\\ldots,d_n$。它们至少为五，且总和是 $L$。一个中心也算：它绕一圈回到自己，唯一间距是 $L$。这说明 $5n\\leq L$。\n\n把每个间距减去四，得到正整数 $r_i=d_i-4$，满足\n\n$$\n r_1+\\cdots+r_n=L-4n,\\qquad r_i\\geq1.\n$$\n\n这类有顺序的拆分叫正整数合成。把 $L-4n$ 个点排成一行，在相邻点的 $L-4n-1$ 个空隙中选 $n-1$ 个切口，就有 $\\binom{L-4n-1}{n-1}$ 种拆分。二项式系数 $\\binom ab$ 表示从 $a$ 件东西中选 $b$ 件的数量。\n\n标记中心的位置有 $L$ 种。反过来，给定位置和有序间距，就能唯一恢复整圈中心。每组未标记摆法有恰好 $n$ 个中心可以标记，所以\n\n$$\n A_{L,n}=\\frac Ln\\binom{L-4n-1}{n-1}\n$$\n\n是中心组的数目。即使摆法有旋转对称性，也应除以 $n$，而不是除以对称群大小：我们数的是带编号位置上的中心标记。\n\n摆好中心后，若有 $k$ 个 $X$ 和 $n-k$ 个 $Y$，能量为 $2k-n$。解方程得到 $k=(n+E)/2$。如果它不是 $0$ 到 $n$ 之间的整数，就没有这种标签；否则有 $\\binom n{(n+E)/2}$ 种。\n::: {.theorem #closed-count title=\"标记间距计数（原文定理 1）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s1\" lean=\"D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result\"}\n对每个整数 $L\\geq5$ 和每个整数 $E$，令 $D_L(E)$ 为编号圆环上、中心间距至少为五且总能量为 $E$ 的 $X/Y$ 标签摆法数，包括空摆法。则\n\n$$\n\\begin{aligned}\nD_L(E)&=\\mathbf1_{E=0}\\\\\n&\\quad+\\sum_{n=1}^{\\lfloor L/5\\rfloor}\n\\frac Ln\\binom{L-4n-1}{n-1}b_n(E),\n\\end{aligned}\n$$\n\n其中 $b_n(E)=\\binom n{(n+E)/2}$ 当 $|E|\\leq n$ 且 $n+E$ 为偶数；其他情形取零。$\\mathbf1_{E=0}$ 在 $E=0$ 时为一，其他时候为零。\n:::\n\n::: proof\n前面的标记间距对应是一个双射：每份带标记摆法恰对应一个起点和一份正整数合成。因此 $nA_{L,n}=L\\binom{L-4n-1}{n-1}$，除法没有余数。等价地，$A_{L,n}=\\frac L{L-4n}\\binom{L-4n}{n}$；两个分母在求和范围内都为正。对每组中心乘上标签数，按 $n$ 求和，再添上空摆法即得结论。所引 Lean 定理核对的是这项组合计数，使用自然数的精确整除形式。\n:::\n\n例如 $L=16,E=0$ 时，只有空摆法与两个中心有贡献。$A_{16,2}=8\\binom71=56$，每组有两种零分标签，故 $D_{16}(0)=113$。下表来自论文，负能量的数目由交换 $X,Y$ 得到。\n\n| $L\\backslash E$ | $0$ | $1$ | $2$ | $3$ | $4$ |\n|---|---:|---:|---:|---:|---:|\n| 16 | 113 | 64 | 56 | 16 | 0 |\n| 18 | 163 | 198 | 81 | 60 | 0 |\n| 20 | 251 | 440 | 130 | 140 | 5 |\n\n这里例如 $L=16,E=2$ 的 56 是泡空间计数；原文完整谱的相应数目是 57。一个能算出闭式公式的子空间，仍然可能漏掉别的态。\n\n## 同一个机制能说明什么\n\n以下各项是 Ma 与 Zhang 论文中相应结果的转述，并给出其书面论证的要点。它们超出上面 Lean 定理直接陈述的范围。\n::: {.remark #general-spacing title=\"任意最小间距（原文推论 2）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s2\"}\n对整数 $s\\geq2,L\\geq s$，若最小中心间距改为 $s$，则对每个 $E\\in\\mathbb Z$，\n\n$$\n\\begin{gathered}\nD^{(s)}_L(E)=\\mathbf1_{E=0}\\\\\n{}+\\sum_{n=1}^{\\lfloor L/s\\rfloor}\n\\frac Ln\\binom{L-(s-1)n-1}{n-1}b_n(E).\n\\end{gathered}\n$$\n\n只需把每个间距减去 $s-1$，其余双射与标签计数不变。普通间距的无标签系数是 Kaplansky 的经典结果；这里是带正负标签的表述。\n:::\n\n满摆时尤其简单。若 $L=5q$ 且放 $q$ 个中心，所有间距只能都是五，故中心组正是模五的五个剩余类。\n::: {.remark #packing-bound title=\"满摆下界与零附近增长（原文推论 3）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s3\"}\n对 $q\\geq1$ 及 $0\\leq k\\leq q$，\n\n$$\n D_{5q}(2k-q)\\geq5\\binom qk.\n$$\n\n对整数 $m\\geq1$，有 $D_{10m}(0)\\geq5\\binom{2m}m\\geq5\\,4^m/(2m+1)$。更一般地，对整数 $h$、$|h|\\leq m/4$ 和 $\\delta\\in\\{0,1\\}$，\n\n$$\n D_{10m}(2h+\\delta)\\geq\n \\frac{5\\,4^m}{2m+1}\\exp(-4h^2/m).\n$$\n\n第一式只数五个满摆中心组。中央二项式系数至少是 $2m+1$ 个系数的平均值。离中心 $h$ 步时，系数比是 $\\prod_{j=1}^{|h|}(m-j+1)/(m+j)$；在给定范围内它至少为 $\\exp(-4h^2/m)$。奇能量的情形从满摆中删去一个中心：得到 $10m$ 个互不相同的中心组，贡献 $10m\\binom{2m-1}{m+h}=5(m-h)\\binom{2m}{m+h}$。这解释了为什么两种能量奇偶性都有指数多的近零态。2021 年原文已有偶数 $q$ 的满摆论证；这里给出精确的双奇偶窗口。\n:::\n::: {.remark #printed-bound title=\"修正正指数下界（原文命题 4）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s4\"}\n2021 年原文式 (3.7) 印出的\n\n$$\n R(q,k)=5\\,2^q\\sqrt{\\frac2{\\pi q}}\n \\exp\\!\\left(2q(k/q-1/2)^2\\right)\n$$\n\n不能在其声称的整个能量范围内作为 $D_{5q}(2k-q)$ 的下界。取 $q=20,k=19$，即 $L=100,E=18$，只有 $n=18,20$ 贡献，精确计数是\n\n$$\n\\begin{aligned}\nD_{100}(18)&=\\frac{100}{18}\\binom{27}{17}+5\\binom{20}{19}\\\\\n&=46\\,868\\,350.\n\\end{aligned}\n$$\n\n由 $\\pi<4,e>2$ 得 $R(20,19)>5\\,2^{28}/7>46\\,868\\,350$，所以不等式方向的要求失败。可靠的替代是上面的精确二项式下界。这个修正保留“零附近随尺寸指数增长”的结论，没有否定整个泡构造。\n:::\n\n## 加一个交错场：两种“零”为什么不同\n\n现在只讨论原自旋模型的偶数长度。给奇偶位置相反的外场，定义\n\n$$\n H_\\Delta=H_3+\\frac\\Delta2 H_s,\\qquad\n H_s=\\sum_j(-1)^j\\sigma_j^z.\n$$\n\n$\\Delta$ 是任意实数场强。零模就是被某个算子变为零的态，等价于该算子的零能量本征态。“每个场强下都有一些零模”与“同一批态同时被 $H_3,H_s$ 消去”并不一样：前者可以随场强改变自己的方向，后者不能。\n\n一组中心若有同样多的奇中心和偶中心，就称为平衡。设它有 $2r$ 个中心。场使每个独立泡的两档能量变成 $\\pm\\sqrt{1+9\\Delta^2/4}$，而平衡让整体偏移抵消。选 $r$ 个正档和 $r$ 个负档，总能量仍为零。\n::: {.remark #balanced-count title=\"平衡中心组及其零模（原文推论 5）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s5\"}\n对偶数长度 $L$，$B_{L,r}$ 表示有 $r$ 个奇中心和 $r$ 个偶中心的合法中心组数。对 $r\\geq1$，\n\n$$\n\\begin{gathered}\nB_{L,r}=\\frac L2\\sum_{k=1}^r\\frac{c_{L,r,k}}k,\\\\\nc_{L,r,k}=\\binom{r-1}{k-1}^{\\!2}\n\\binom{L/2-4r+k-1}{2r-1}.\n\\end{gathered}\n$$\n\n此处上标小于下标或上标为负的二项式系数取零。连同真空，平衡片段在每个实数场强贡献\n\n$$\n Z_L^{\\mathrm{bal}}=1+\\sum_{r=1}^{\\lfloor L/10\\rfloor}B_{L,r}\\binom{2r}r\n$$\n\n个零模，得到 $Z_{16}^{\\mathrm{bal}}=65,Z_{18}^{\\mathrm{bal}}=91,Z_{20}^{\\mathrm{bal}}=151$。这些是对整个系统的贡献，不是完整零模数。\n\n计数时，再记录沿圆周的中心奇偶串。若各有 $k$ 段奇、偶连续段，就有 $2k$ 个改变奇偶的间距，至少为五；其余间距为偶数，至少为六。扣掉最小总长 $12r-2k$ 后，剩余长度以二为单位分给 $2r$ 个间距。组合数计算这些分配，再消去中心和连续段的标记，得到公式。每个片段乘上 $\\binom{2r}r$ 即得零模贡献。\n:::\n::: {.remark #catalan-kernel title=\"同时零模的 Catalan 数（原文推论 6）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s6\"}\n一个平衡的 $2r$ 中心片段中，$\\ker H_3\\cap\\ker H_s$ 的维数为\n\n$$\n C_r=\\binom{2r}r-\\binom{2r}{r+1}\n =\\frac1{r+1}\\binom{2r}r.\n$$\n\n这是 Catalan 数；泡空间总共有 $1+\\sum_{r\\geq1}B_{L,r}C_r$ 个同时零模，其中只有可容纳的 $r$ 有贡献。每片段在 $2r=0,2,4,6,8,10,12$ 时依次为 $1,1,2,5,14,42,132$。\n\n解释差值的关键是一个“向上移动”的线性映射。经局部基变换，算子成为 $H_3=2J_x,H_s=6J_z+dI$，其中 $d=n_{\\mathrm{odd}}-n_{\\mathrm{even}}$，$J_x,J_y,J_z$ 是这些二态泡的总自旋算子。平衡时 $d=0$。零权空间中正负标签相等，有 $\\binom{2r}r$ 维；升一步的空间有 $\\binom{2r}{r+1}$ 维。升算子 $J_+=J_x+iJ_y$ 从前者满射到后者，因此它的核恰为两者维数之差。\n\n为何满射？它的伴随 $J_-$ 在权一空间满足 $\\|J_-w\\|^2=\\|J_+w\\|^2+2\\|w\\|^2$，所以是单射。算子的对易关系又说明零权中的这个核正好同时被 $J_x,J_z$ 消去。若 $d\\ne0$，同样关系会迫使 $J_zv=0$ 与 $J_zv=-dv/6$ 同时成立，故没有非零同时零向量。不同中心组支持不交，维数可相加。这与每个场强下都有 $\\binom{2r}r$ 个零模是两个不同问题。\n:::\n\n## 不平衡并不排除特殊场强下的零模\n\n当奇中心更多或偶中心更多时，出现整体能量偏移。一般场强下它不能抵消局部能量和；在某些精确的场强，抵消却可能发生。\n::: {.remark #field-resonance title=\"场谱与共振例外（原文推论 7）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s7\"}\n一个有 $n$ 个中心、不平衡度为 $d=n_{\\mathrm{odd}}-n_{\\mathrm{even}}$ 的片段，其本征值为\n\n$$\n\\begin{aligned}\nE_{n,d,k}(\\Delta)&=\\frac{\\sqrt{4+9\\Delta^2}}2(2k-n)\\\\\n&\\quad+\\frac\\Delta2d,\\qquad0\\leq k\\leq n,\n\\end{aligned}\n$$\n\n相应标签重数是 $\\binom nk$。对 $\\Delta\\ne0,d\\ne0$，存在零模当且仅当存在允许的 $s=2k-n\\ne0$ 满足\n\n$$\n\\begin{gathered}\nd^2>9s^2,\\\\\n\\Delta^2=\\frac{4s^2}{d^2-9s^2},\\qquad s\\Delta d<0.\n\\end{gathered}\n$$\n\n谱式来自独立的二态算子求和。令谱式为零后平方可得前两个条件，但必须保留第三个符号条件，才能去掉平方引入的伪解。\n\n取 $L=48$，中心为 $1,7,13,19,25,31,37,43$，所有圆周间距为六，且全是奇中心。因此 $n=d=8$。在 $\\Delta=2/\\sqrt7$ 时，每个泡的能量大小是 $4/\\sqrt7$，整体偏移为 $8/\\sqrt7$。选三个正档和五个负档，和为 $-8/\\sqrt7$，正好抵消偏移，共有 $\\binom83=56$ 个零模。\n\n这修正了原文 VI.A 节“不平衡片段在任何非零场下都失去零模”的无例外表述。对固定长度，例外场强只有有限多个；原文小尺寸表格仍可成立。它也没有给出不平衡片段的同时零模。\n:::\n\n## 两个物理边界：少算一个态与少写一个相位\n::: {.remark #nonexhaustion title=\"十四格的非泡本征态（原文推论 8）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s8\"}\n在 $L=14$ 时，$H_3$ 在 $E=2$ 与 $E=-2$ 各至少有 36 个线性独立本征态，泡空间却各恰有 35 个。\n\n组合式给出 $D_{14}(\\pm2)=7\\binom51=35$。额外的态来自 2021 年作者自己的色散构造：设 $u_j$ 的上自旋在 $j,j+3$，$v_j$ 的上自旋在 $j,j+2,j+4$，下标模 14。28 个基态互不相同，局部作用满足 $H_3u_j=v_{j-1}+v_j,H_3v_j=u_j+u_{j+1}$。因此 $\\sum_j(u_j+v_j)$、$\\sum_j(u_j-v_j)$ 的能量分别为 $2,-2$。\n\n这些图案不能拼成互相分离的泡，故与泡态正交。于是每个能量至少多出一个方向。这反驳的是“所有长度都耗尽端点本征态”的字面猜想；它不证明十四是最小反例，也没有解决偶数 $L\\geq16$ 的耗尽问题。\n:::\n::: {.remark #bubble-dynamics title=\"时间演化的相位与偏移（原文推论 9）\" mathesis=\"collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s9\"}\n在偶数链中，从单个 $X_{1,j}$ 开始，对每个实数 $t$，\n\n$$\n\\begin{gathered}\n\\begin{aligned}\ne^{-itH_3}|X_{1,j}\\rangle\n&=\\cos t\\,|X_{1,j}\\rangle\\\\\n&\\quad-i\\sin t\\,|X_{2,j}\\rangle,\n\\end{aligned}\\\\\nM_s(t)=(-1)^{j+1}(1+3\\cos2t).\n\\end{gathered}\n$$\n\n对有 $n$ 个中心、初始局部符号 $\\eta_j\\in\\{1,-1\\}$ 的泡 Fock 乘积态，演化为 $\\bigotimes_j e^{-it\\tau_j^x}|\\eta_j\\rangle$，且\n\n$$\n M_s(t)=-\\sum_j(-1)^j(1+3\\eta_j\\cos2t).\n$$\n\n这里 Fock 态指每个泡初始选择确定的 $X_1$ 或 $X_2$，$\\eta=+1$ 对应 $X_1$；$M_s$ 是交错磁化的期望值。因为 $(\\tau^x)^2=I$，指数直接化成 $I\\cos t-i\\tau^x\\sin t$，相对相位 $-i$ 不能删掉。两张图案的磁化分别是 $-4(-1)^j,2(-1)^j$，按概率 $\\cos^2t,\\sin^2t$ 加权，得到常数偏移一和余弦项三。全朝下背景在偶数链的交错磁化为零。\n\n这补上原文式 (7.1) 的相对相位和式 (7.4) 的常数项；所述对角可观测量的周期 $\\pi$ 保持不变。\n:::\n\n## 这项工作的来处与下一步\n\n闭式中心数并非首次出现。Kaplansky 在 1943 年给出经典圆周间隔系数，Guo 后来明确记录这一归属。Hoshino 的 2007 年博士论文，以及 Brown–Hoshino 的论文（2008 年在线、2009 年印刷）给出循环图幂的独立集多项式。独立集就是任意两点都没有冲突的顶点组；在 $C_L^4$ 中，沿圆周距离至多四的位置互相冲突，所以它恰好编码这里的中心组。将每个中心的变量换成 $z+z^{-1}$，再取 $z^E$ 的系数，得到 $D_L(E)=[z^E]I(C_L^4,z+z^{-1})$。Kong 的 OEIS A058368 在 2003 年也已记录无标签总数。\n\nMa 与 Zhang 把这个已有枚举接到 2021 年提出的能量分辨问题，给出标记间距的另一种证明，并展开奇偶细化、Catalan 维数及具体修正。2021 年原文已有局部片段、满摆思路、平衡片段的二项式数，以及用于十四格反例的色散态；贡献应按这些具体内容分清。\n\n学术报告把同一条线索展开为模型、双射、精确结论与边界，备注中保留推导。\n\n::: {.slides src=\"bubble-seminar\"}\n中英文逐帧对应的学术 Beamer 报告，附讲者备注。\n:::\n\n所引 [Lean 计数声明](lean:D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result) 的对象是有限中心集与其 $X$ 子集；它对所有 $L\\geq5,E\\in\\mathbb Z$ 成立，包括奇数长度、真空、负能量和不允许的奇偶情形。物理原模型取偶数长度。这个声明不包含哈密顿量对应、完整谱、场共振或时间演化。后面八项的形式化工作分别在共享请求 [任意间距](https://github.com/the-omega-institute/trureturing-requests/issues/68)、[近零下界](https://github.com/the-omega-institute/trureturing-requests/issues/69)、[印式修正](https://github.com/the-omega-institute/trureturing-requests/issues/70)、[平衡计数](https://github.com/the-omega-institute/trureturing-requests/issues/71)、[Catalan 维数](https://github.com/the-omega-institute/trureturing-requests/issues/72)、[场共振](https://github.com/the-omega-institute/trureturing-requests/issues/73)、[十四格非耗尽](https://github.com/the-omega-institute/trureturing-requests/issues/74)、[泡动力学](https://github.com/the-omega-institute/trureturing-requests/issues/75) 中协调。欢迎选择一个具体数学步骤参与，例如奇偶细化的摆法计数或 Catalan 核维数公式；参与方法见[贡献指南](https://github.com/the-omega-institute/trureturing/blob/dev/docs/CONTRIBUTING.md)。\n\n组合公式不决定非泡整数态的增长、体积律纠缠、非泡动力学、高维模型或 Floquet 实现；一般步长分离的纯双射问题也不在此范围内。可以带着一个明确的问题离开：哪些其他物理片段，也能先化成一个可数的圆周间距对象？\n\n## 阅读来源\n\n- Haobo Ma、Wenlin Zhang，本文[第三版公开记录](https://mathesis-omega-research.apps.chrono-ai.fun/papers/mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy?version=3)，第 1—4 节及来源覆盖表，CC-BY-4.0。\n- Bhaskar Mukherjee、Debasish Banerjee、K. Sengupta、Arnab Sen，*Minimal model for Hilbert space fragmentation with local constraints*，Phys. Rev. B 104, 155117 (2021)，[DOI](https://doi.org/10.1103/PhysRevB.104.155117)。页码与式号依 [arXiv:2106.14897v3](https://arxiv.org/abs/2106.14897v3)。\n- R. Hoshino，*Independence Polynomials of Circulant Graphs*，2007，[博士论文](https://www.mscs.dal.ca/~hoshino/mythesis.pdf)，定理 2.3，第 12—14 页。\n- J. Brown、R. Hoshino，*Independence polynomials of circulants with an application to music*，Discrete Mathematics 309, 2292–2304 (2009；2008 年在线)，[DOI](https://doi.org/10.1016/j.disc.2008.05.003)，定理 3.3。\n- V. J. W. Guo，*A new proof of a theorem of Mansour and Sun*，[DOI](https://doi.org/10.1016/j.ejc.2007.11.024)，第 1 页记录 Kaplansky (1943) 的间隔公式；Y. Kong，[OEIS A058368](https://oeis.org/A058368)，2003 年最早记录。\n\n<section hidden=\"hidden\">\n\n```{=typst}\n#pagebreak()\n```\n\n</section>\n",
          "environments": [
            {
              "id": "",
              "kind": "film",
              "attrs": {
                "src": "001-marked-gaps"
              },
              "lean": []
            },
            {
              "id": "closed-count",
              "kind": "theorem",
              "attrs": {
                "title": "标记间距计数（原文定理 1）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s1",
                "lean": "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result"
              },
              "lean": [
                "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result"
              ]
            },
            {
              "id": "",
              "kind": "proof",
              "attrs": {},
              "lean": []
            },
            {
              "id": "general-spacing",
              "kind": "remark",
              "attrs": {
                "title": "任意最小间距（原文推论 2）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s2"
              },
              "lean": []
            },
            {
              "id": "packing-bound",
              "kind": "remark",
              "attrs": {
                "title": "满摆下界与零附近增长（原文推论 3）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s3"
              },
              "lean": []
            },
            {
              "id": "printed-bound",
              "kind": "remark",
              "attrs": {
                "title": "修正正指数下界（原文命题 4）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s4"
              },
              "lean": []
            },
            {
              "id": "balanced-count",
              "kind": "remark",
              "attrs": {
                "title": "平衡中心组及其零模（原文推论 5）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s5"
              },
              "lean": []
            },
            {
              "id": "catalan-kernel",
              "kind": "remark",
              "attrs": {
                "title": "同时零模的 Catalan 数（原文推论 6）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s6"
              },
              "lean": []
            },
            {
              "id": "field-resonance",
              "kind": "remark",
              "attrs": {
                "title": "场谱与共振例外（原文推论 7）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s7"
              },
              "lean": []
            },
            {
              "id": "nonexhaustion",
              "kind": "remark",
              "attrs": {
                "title": "十四格的非泡本征态（原文推论 8）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s8"
              },
              "lean": []
            },
            {
              "id": "bubble-dynamics",
              "kind": "remark",
              "attrs": {
                "title": "时间演化的相位与偏移（原文推论 9）",
                "mathesis": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s9"
              },
              "lean": []
            },
            {
              "id": "",
              "kind": "slides",
              "attrs": {
                "src": "bubble-seminar"
              },
              "lean": []
            }
          ]
        },
        {
          "path": "books/mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy/zh/SUMMARY.md",
          "blob": "63159fdcea4e6d4dfe31507adbe45bba7c707587",
          "sha256": "e6a82fc9a7abf74308f1044514aae4a3fd3ef4d29a262878c0e7ebf3dcda4219",
          "text": "# Summary\n\n[一圈泡如何变成一道计数题](README.md)\n",
          "environments": []
        }
      ],
      "mapping": {
        "book": "mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy",
        "pending_claims": [],
        "results": {
          "closed-count": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s1",
            "gids": [
              "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result"
            ],
            "comparison_verdict": "same",
            "compared_public_gid": "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result",
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973"
          },
          "general-spacing": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s2",
            "gids": [],
            "comparison_verdict": "special case",
            "compared_public_gid": "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result",
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973",
            "formalization_request": {
              "label": "Energy-resolved cycle counts with arbitrary minimum gap",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/68"
            }
          },
          "packing-bound": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s3",
            "gids": [],
            "comparison_verdict": "variant",
            "compared_public_gid": "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result",
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973",
            "formalization_request": {
              "label": "Full-packing and two-parity near-zero bubble lower bounds",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/69"
            }
          },
          "printed-bound": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s4",
            "gids": [],
            "comparison_verdict": "variant",
            "compared_public_gid": "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result",
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973",
            "formalization_request": {
              "label": "Exact counterexample to the printed positive-exponent bubble bound",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/70"
            }
          },
          "balanced-count": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s5",
            "gids": [],
            "comparison_verdict": "variant",
            "compared_public_gid": "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result",
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973",
            "formalization_request": {
              "label": "Parity-refined placements and balanced-fragment zero modes",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/71"
            }
          },
          "catalan-kernel": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s6",
            "gids": [],
            "comparison_verdict": "none",
            "compared_public_gid": null,
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973",
            "formalization_request": {
              "label": "Catalan multiplicity of simultaneous bubble zero modes",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/72"
            }
          },
          "field-resonance": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s7",
            "gids": [],
            "comparison_verdict": "none",
            "compared_public_gid": null,
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973",
            "formalization_request": {
              "label": "Bubble field spectrum and imbalanced zero-mode resonance",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/73"
            }
          },
          "nonexhaustion": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s8",
            "gids": [],
            "comparison_verdict": "variant",
            "compared_public_gid": "D5/S3/Quantum/SpinChains/BubbleEigenstateDegeneracy.result",
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973",
            "formalization_request": {
              "label": "Non-bubble endpoint eigenstates at chain length fourteen",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/74"
            }
          },
          "bubble-dynamics": {
            "claim": "collected:mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy:3:s9",
            "gids": [],
            "comparison_verdict": "none",
            "compared_public_gid": null,
            "comparison_commit": "f7ba557ae2a5d2c3a3a519e0713d65ac86af2973",
            "formalization_request": {
              "label": "Correct bubble evolution phase and staggered magnetization offset",
              "url": "https://github.com/the-omega-institute/trureturing-requests/issues/75"
            }
          }
        },
        "stage": "complete",
        "titles": {
          "en": "Zero-mode corrections and closed bubble counts in Mukherjee et al. (2021, Sec. III, p. 7, third paragraph): extending Hoshino (2007) and Brown–Hoshino (2008)",
          "zh": "Zero-mode corrections and closed bubble counts in Mukherjee et al. (2021, Sec. III, p. 7, third paragraph): extending Hoshino (2007) and Brown–Hoshino (2008)"
        },
        "version": 3,
        "work": "mukherjee-banerjee-sengupta-sen-2021-bubble-eigenstate-degeneracy"
      },
      "mapping_blob": "de71e31a625e69a8afd96f6193794f7e8e80c52e",
      "mapping_sha256": "3c99adc1ee1ef8fc2010420971d32982d35282173892ab52f60a36683a709cd6"
    }
  ]
}
"####;
