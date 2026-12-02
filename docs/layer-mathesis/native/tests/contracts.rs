mod support;
use mathesis_layer::{
    book::{self, Env},
    history, layout, migration, paper, requests,
    util::*,
};
use serde_json::{json as v, Value};
use std::{collections::BTreeMap, fs, process::Command};
use support::*;
fn request(n: &str, label: &str) -> Value {
    v!({"comparison_verdict":"none","formalization_request":{"url":format!("https://github.com/the-omega-institute/trureturing-requests/issues/{n}"),"label":label}})
}
#[test]
fn canonical_request_order_dedup_and_no_receipt() {
    let mapping = v!({"results":{"a":request("24","Theorem 1"),"b":request("24","Corollary 2"),"c":request("3","Lemma 2")}});
    let links = requests::result_requests(&mapping).unwrap();
    assert_eq!(
        links[0]["url"],
        request("3", "")["formalization_request"]["url"]
    );
    assert_eq!(links[1]["label"], "Corollary 2; Theorem 1");
    assert!(links[1].get("status").is_none());
}
#[test]
fn canonical_request_guards() {
    for url in [
        "https://example.org/24",
        "https://github.com/the-omega-institute/trureturing-requests/pull/24",
        "https://github.com/the-omega-institute/trureturing-requests/issues/24#comment",
        "https://github.com/the-omega-institute/trureturing-requests/issues/0",
    ] {
        let mut row = request("24", "Theorem 1");
        row["formalization_request"]["url"] = v!(url);
        assert!(requests::result_requests(&v!({"results":{"a":row}})).is_err());
    }
    for label in ["", " Theorem 1", "Theorem\n1", "x\r y"] {
        assert!(requests::result_requests(&v!({"results":{"a":request("24",label)}})).is_err());
    }
    let mut row = request("24", "Theorem 1");
    row["comparison_verdict"] = v!("same");
    assert!(requests::result_requests(&v!({"results":{"a":row}})).is_err());
}
#[test]
fn clean_layout_and_projection() {
    let t = fixture();
    assert_eq!(errors(t.path()), "");
    paper::projection(&layer(), t.path()).unwrap();
    put(
        t.path(),
        "books/adapter-fixture/figures/diagram.py",
        "# Reusable figure generator\n",
    );
    put(
        t.path(),
        "books/adapter-fixture/figures/diagram.zh.svg",
        "<svg/>",
    );
    assert_eq!(errors(t.path()), "");
}
#[test]
fn layout_rejects_unknown_entries_and_publishes_only_the_selected_book() {
    let t = fixture();
    for name in ["random.txt", "unexpected"] {
        if name.contains('.') {
            put(t.path(), name, "fixture");
        } else {
            fs::create_dir(t.path().join(name)).unwrap();
        }
        assert!(errors(t.path()).contains("unknown root entry"));
        if name.contains('.') {
            fs::remove_file(t.path().join(name)).unwrap();
        } else {
            fs::remove_dir(t.path().join(name)).unwrap();
        }
    }
    put(t.path(), "books/another/book.toml", "");
    assert!(errors(t.path()).contains("extra books"));
    fs::remove_dir_all(t.path().join("books/another")).unwrap();
    let root = t.path();
    let site = fs::read_to_string(root.join("site.toml")).unwrap();
    for slug in ["example-monograph", "example-primer"] {
        put(root, &format!("books/{slug}/book.toml"), "[book]\n");
    }
    assert!(errors(root).contains("must be hidden by [books].hide"));
    let hidden = site.replace("hide=[]", "hide=['example-monograph','example-primer']");
    put(root, "site.toml", &hidden);
    assert_eq!(errors(root), "");
    put(
        root,
        "site.toml",
        site.replace("hide=[]", "hide=['example-*','adapter-fixture']"),
    );
    assert!(errors(root).contains("must cover only reference books"));
    put(root, "site.toml", &hidden);
    put(root, "books/example-other/book.toml", "[book]\n");
    assert!(errors(root).contains("forbids extra books"));
}

#[test]
fn skeleton_requires_each_content_entry() {
    let t = fixture();
    for name in strings(&layer().rules().unwrap()["content"]).unwrap() {
        let path = t.path().join("books/adapter-fixture").join(name);
        let saved = path.with_extension("saved");
        fs::rename(&path, &saved).unwrap();
        assert!(errors(t.path()).contains("requires the bilingual content skeleton"));
        fs::rename(saved, path).unwrap();
    }
}
#[test]
fn short_slug_needs_recorded_reason() {
    let t = fixture();
    fs::rename(
        t.path().join("books/adapter-fixture"),
        t.path().join("books/short"),
    )
    .unwrap();
    let mut m = json(&t.path().join(".mathesis/book.json")).unwrap();
    m["book"] = v!("short");
    save(t.path(), ".mathesis/book.json", &m);
    assert!(errors(t.path()).contains("short_slug_reason"));
    m["short_slug_reason"] = v!("Documented short name for structural fixture.");
    save(t.path(), ".mathesis/book.json", &m);
    paper::front(t.path()).unwrap();
    assert_eq!(errors(t.path()), "");
}
#[test]
fn layout_checks_all_debris_and_output_patterns() {
    let t = fixture();
    let rules = layer().rules().unwrap();
    for pattern in strings(&rules["forbidden_filenames"]).unwrap() {
        let name = format!(
            "books/adapter-fixture/assets/{}",
            pattern.replace('*', "sample")
        );
        put(t.path(), &name, "debris");
        assert!(errors(t.path()).contains("preparation debris"), "{name}");
        fs::remove_file(t.path().join(name)).unwrap();
    }
    for suffix in strings(&rules["built_suffixes"]).unwrap() {
        let name = format!("books/adapter-fixture/assets/rendered{suffix}");
        put(t.path(), &name, "output");
        assert!(errors(t.path()).contains("built output"));
        fs::remove_file(t.path().join(name)).unwrap();
    }
    let name = "books/adapter-fixture/assets/large.png";
    put(t.path(), name, vec![0u8; 2097153]);
    assert!(errors(t.path()).contains("exceeds 2 MiB"));
}
#[test]
fn forbidden_directories_and_python_content_rejected() {
    let t = fixture();
    for name in [
        "books/adapter-fixture/assets/logs/result.txt",
        "docs/project/notes.md",
        "books/adapter-fixture/en/helper.py",
        "books/adapter-fixture/unknown/item.txt",
    ] {
        put(t.path(), name, "fixture");
    }
    let errors = errors(t.path());
    assert!(errors.contains("preparation debris"));
    assert!(errors.contains("Python source only"));
    assert!(errors.contains("documented book content"));
}
#[test]
fn machinery_metadata_and_manifests_are_not_arbitrary_allowlists() {
    let t = fixture();
    put(t.path(), "docs/unknown.md", "not installed machinery");
    assert!(errors(t.path()).contains("not listed in an installed template manifest"));
    put(t.path(), "template.d/extra.txt", "unowned");
    assert!(errors(t.path()).contains("only installed layer configs"));
    fs::remove_file(t.path().join("template.d/mathesis.manifest.json")).unwrap();
    assert!(errors(t.path()).contains("requires its template manifest"));
}
#[test]
fn generated_inventory_does_not_bless_other_zones_or_missing_files() {
    let t = fixture();
    let mut m = json(&t.path().join(".mathesis/generated.json")).unwrap();
    m["generated_paths"]
        .as_array_mut()
        .unwrap()
        .push(v!("books/adapter-fixture/en/README.md"));
    m["sha256"]["books/adapter-fixture/en/README.md"] =
        v!(digest(&t.path().join("books/adapter-fixture/en/README.md")).unwrap());
    save(t.path(), ".mathesis/generated.json", &m);
    assert!(errors(t.path()).contains("cannot claim content"));
    m["generated_paths"]
        .as_array_mut()
        .unwrap()
        .push(v!("paper.pdf"));
    save(t.path(), ".mathesis/generated.json", &m);
    assert!(errors(t.path()).contains("duplicated"));
}

#[test]
fn author_owned_proof_area_is_outside_frozen_inputs_and_survives_front_refresh() {
    let t = fixture();
    let root = t.path();
    let proof = "lean/proofs/sample/Solution.lean";
    put(root, proof, "-- Structural file fixture\n");
    for name in ["paper-proof.yml", "paper-publish.yml"] {
        put(
            root,
            &format!(".github/workflows/{name}"),
            "name: Selected paper-owned workflow fixture\n",
        );
    }
    assert!(!root.join("lean/targets.json").exists());
    assert_eq!(errors(root), "");
    command_ok(cli(root, &["check", "--layout-only"]));
    let before = snapshot(root);
    paper::front(root).unwrap();
    assert_eq!(snapshot(root), before);

    let mut manifest = json(&root.join(".mathesis/generated.json")).unwrap();
    manifest["generated_paths"]
        .as_array_mut()
        .unwrap()
        .push(v!(proof));
    manifest["sha256"][proof] = v!(digest(&root.join(proof)).unwrap());
    save(root, ".mathesis/generated.json", &manifest);
    assert!(errors(root).contains("cannot claim content"));
    assert!(paper::projection(&layer(), root).is_err());

    put(root, "lean/proofs/sample/preparation.log", "fixture");
    let (moves, protected) = layout::tidy(&layer(), root, false, None).unwrap();
    assert!(moves.is_empty());
    assert!(protected
        .iter()
        .any(|(name, _)| name == "lean/proofs/sample/preparation.log"));
}

#[test]
fn frozen_prefix_and_generated_guide_are_separate_fences() {
    let t = fixture();
    let path = t.path().join("README.md");
    let before = fs::read(&path).unwrap();
    let prefix = paper::catalog_bytes(t.path(), "README.md").unwrap();
    let mut edit = before.clone();
    edit.extend_from_slice(b"unreviewed guide edit\n");
    fs::write(&path, edit).unwrap();
    assert!(errors(t.path()).contains("generated repository guide differs"));
    paper::front(t.path()).unwrap();
    assert_eq!(fs::read(&path).unwrap(), before);
    let mut edit = before;
    edit[2] = b'X';
    fs::write(&path, edit).unwrap();
    assert!(paper::front(t.path())
        .unwrap_err()
        .to_string()
        .contains("prefix hash mismatch"));
    assert_eq!(prefix, b"# Frozen catalog fixture\n");
}
#[test]
fn projection_rejects_rehashed_citation_and_node_identity_tampering() {
    let t = fixture();
    put(t.path(),"CITATION.cff","title: \"Wrong title\"\nversion: \"1\"\nlicense: \"CC-BY-4.0\"\nauthors:\n  - name: \"Structural fixture author\"\n");
    let mut m = json(&t.path().join(".mathesis/generated.json")).unwrap();
    m["sha256"]["CITATION.cff"] = v!(digest(&t.path().join("CITATION.cff")).unwrap());
    save(t.path(), ".mathesis/generated.json", &m);
    assert!(paper::projection(&layer(), t.path())
        .unwrap_err()
        .to_string()
        .contains("title differs"));
}
#[test]
fn review_requires_one_record_and_exact_comparison_scope() {
    let t = fixture();
    let mut m = json(&t.path().join(".mathesis/book.json")).unwrap();
    m["results"] = v!({"fixture":{"claim":"collected:adapter-fixture:1:fixture","gids":[],"comparison_verdict":"none","compared_public_gid":null,"comparison_commit":"a".repeat(40)}});
    assert!(!layout::review_issues(t.path(), &m).unwrap().is_empty());
    save(
        t.path(),
        ".mathesis/review.json",
        &v!({"results":{"fixture":{"comparison_verdict":"none","compared_public_gid":null,"comparison_commit":"a".repeat(40),"scope":"Structural comparison fixture, no mathematics."}}}),
    );
    assert!(layout::review_issues(t.path(), &m).unwrap().is_empty());
    put(t.path(), ".mathesis/REVIEW.md", "duplicate review");
    assert!(layout::review_issues(t.path(), &m).unwrap()[0]
        .1
        .contains("only one"));
    fs::remove_file(t.path().join(".mathesis/review.json")).unwrap();
    put(
        t.path(),
        ".mathesis/REVIEW.md",
        format!(
            "| fixture | none | — | {} | structural scope |\n",
            "a".repeat(40)
        ),
    );
    assert!(layout::review_issues(t.path(), &m).unwrap().is_empty());
}
#[test]
fn tidy_is_reversible_preserves_records_and_is_idempotent() {
    let t = fixture();
    put(
        t.path(),
        "books/example-prior/en/README.md",
        "locally edited example",
    );
    put(t.path(), "docs/project/old.md", "old author notes");
    put(t.path(), "extra.txt", "unique content");
    put(
        t.path(),
        "manuscript/unlisted.tex",
        "publisher repair required",
    );
    let before = snapshot(t.path());
    let (moves, protected) = layout::tidy(&layer(), t.path(), false, None).unwrap();
    assert!(!moves.is_empty());
    assert!(protected
        .iter()
        .any(|(n, _)| n == "manuscript/unlisted.tex"));
    assert_eq!(before, snapshot(t.path()));
    let external = tempfile::tempdir().unwrap();
    let archive = external.path().join("archive");
    layout::tidy(&layer(), t.path(), true, Some(&archive)).unwrap();
    assert_eq!(
        fs::read_to_string(archive.join("extra.txt")).unwrap(),
        "unique content"
    );
    assert_eq!(
        fs::read_to_string(t.path().join("manuscript/unlisted.tex")).unwrap(),
        "publisher repair required"
    );
    assert!(layout::tidy(&layer(), t.path(), false, None)
        .unwrap()
        .0
        .is_empty());
    assert!(layout::tidy(&layer(), t.path(), true, Some(&t.path().join("inside"))).is_err());
}
#[cfg(unix)]
#[test]
fn paths_and_linked_parents_are_never_followed() {
    use std::os::unix::fs::symlink;
    let t = fixture();
    let external = tempfile::tempdir().unwrap();
    put(external.path(), "private", "external");
    symlink(
        external.path(),
        t.path().join("books/adapter-fixture/assets/linked"),
    )
    .unwrap();
    assert!(safe(t.path(), "books/adapter-fixture/assets/linked/private").is_err());
    assert!(errors(t.path()).contains("symlinks"));
    symlink(external.path(), t.path().join("books/example-primer")).unwrap();
    assert!(errors(t.path()).contains("reference book requires a directory"));
    for name in [
        "../private",
        "/private",
        "manuscript/../private",
        "manuscript\\private",
        ".git/config",
    ] {
        assert!(safe(t.path(), name).is_err());
    }
}
#[test]
fn git_ignored_local_outputs_differ_from_tracked_outputs() {
    let t = fixture();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .arg(t.path())
        .status()
        .unwrap()
        .success());
    put(t.path(), "build/untracked.txt", "working output");
    assert_eq!(errors(t.path()), "");
    assert!(Command::new("git")
        .arg("-C")
        .arg(t.path())
        .args(["add", "-f", "build/untracked.txt"])
        .status()
        .unwrap()
        .success());
    assert!(errors(t.path()).contains("unknown root entry"));
}
fn historical(root: &std::path::Path) -> String {
    let name = "versions/v1/paper.pdf";
    put(root, name, b"original published bytes");
    save(
        root,
        history::HISTORY,
        &v!({"schema":"mathesis.collection-history.v1","work":"adapter-fixture","source_commit":"a".repeat(40),"sha256":{name:digest(&root.join(name)).unwrap()}}),
    );
    name.into()
}
#[test]
fn history_checks_inventory_identity_and_preserves_exact_bytes() {
    let t = fixture();
    let name = historical(t.path());
    assert_eq!(errors(t.path()), "");
    let out = tempfile::tempdir().unwrap();
    for _ in 0..2 {
        history::emit(t.path(), out.path(), "adapter-fixture").unwrap();
        assert_eq!(
            fs::read(out.path().join(&name)).unwrap(),
            b"original published bytes"
        );
    }
    assert!(history::files(t.path(), "other").is_err());
    put(t.path(), "versions/v1/extra.lean", "unlisted");
    assert!(history::files(t.path(), "adapter-fixture").is_err());
    fs::remove_file(t.path().join("versions/v1/extra.lean")).unwrap();
    put(t.path(), &name, "changed bytes");
    assert!(history::files(t.path(), "adapter-fixture").is_err());
}
#[test]
fn history_collision_fails_before_overwriting() {
    let t = fixture();
    let name = historical(t.path());
    let out = tempfile::tempdir().unwrap();
    put(out.path(), &name, "unrelated output");
    assert!(history::emit(t.path(), out.path(), "adapter-fixture").is_err());
    assert_eq!(
        fs::read_to_string(out.path().join(name)).unwrap(),
        "unrelated output"
    );
}
#[test]
fn versions_without_history_and_history_traversal_are_refused() {
    let t = fixture();
    let name = historical(t.path());
    let mut record = json(&t.path().join(history::HISTORY)).unwrap();
    for bad in [
        "versions/v1/../../../private",
        "/private",
        "versions/current/paper.pdf",
    ] {
        record["sha256"] = v!({bad:"a".repeat(64)});
        save(t.path(), history::HISTORY, &record);
        assert!(history::files(t.path(), "adapter-fixture").is_err());
    }
    fs::remove_file(t.path().join(history::HISTORY)).unwrap();
    assert!(history::files(t.path(), "adapter-fixture").is_err());
    fs::remove_file(t.path().join(name)).unwrap();
    fs::remove_dir_all(t.path().join("versions")).unwrap();
    assert_eq!(history::files(t.path(), "adapter-fixture").unwrap(), v!({}));
}
#[test]
fn native_mapping_verdicts_do_not_turn_variants_into_proofs() {
    let row = v!({"claim":"collected:adapter-fixture:1:fixture","gids":[],"comparison_verdict":"none","compared_public_gid":null,"comparison_commit":"a".repeat(40)});
    let mut m = v!({"results":{"fixture":row}});
    let mut env = Env {
        id: "fixture".into(),
        kind: "remark".into(),
        attrs: BTreeMap::from([(
            "mathesis".into(),
            "collected:adapter-fixture:1:fixture".into(),
        )]),
        lean: vec![],
    };
    book::mapping_envs(&m, &[env.clone()], "en").unwrap();
    env.kind = "theorem".into();
    assert!(book::mapping_envs(&m, &[env.clone()], "en").is_err());
    env.attrs.insert("status".into(), "written-proof".into());
    book::mapping_envs(&m, &[env.clone()], "en").unwrap();
    m["results"]["fixture"]["comparison_verdict"] = v!("same");
    m["results"]["fixture"]["compared_public_gid"] = v!("D5/S1/Test/Fixture.result");
    assert!(book::mapping_envs(&m, &[env.clone()], "en").is_err());
    env.attrs.remove("status");
    env.lean = vec!["D5/S1/Test/Fixture.result".into()];
    m["results"]["fixture"]["gids"] = v!(env.lean);
    book::mapping_envs(&m, &[env.clone()], "en").unwrap();
    m["results"]["fixture"]["comparison_verdict"] = v!("variant");
    assert!(book::mapping_envs(&m, &[env], "en").is_err());
}
#[test]
fn gid_grammar_preserves_lean_escaped_names() {
    for gid in [
        "D5/S1/Deficit/Three.result",
        "D5/S1/Deficit/Three.Foo.«a.b».of_ρ_eq_self",
        "D1/S2/Test.a₁'",
    ] {
        assert!(book::valid_gid(gid), "{gid}");
    }
    for gid in [
        "example.org/thing",
        "D5/S1/Three.",
        "D5/S1/Three.a.",
        "D5/S1/Three.1a",
        "D5/S1/Three.«bad name»",
        "D5/S1/Three.«x»oops",
        "D5/S1/Three.a..b",
    ] {
        assert!(!book::valid_gid(gid), "{gid}");
    }
}
#[test]
fn unselected_front_and_film_migration_preserve_the_host_readme() {
    let t = fixture();
    let root = t.path();
    fs::remove_file(root.join("paper.json")).unwrap();
    // Even a pre-existing book mapping does not select a catalog paper.
    let readme = b"# Standalone proof project\r\n\r\nOwner instructions.\r\n";
    put(root, "README.md", readme);
    migration::migrate(&layer(), root, "0.6.0").unwrap();
    assert_eq!(fs::read(root.join("README.md")).unwrap(), readme);
    paper::front(root).unwrap();
    assert_eq!(fs::read(root.join("README.md")).unwrap(), readme);
}

#[test]
fn old_hooks_upgrade_with_toml_structure_and_preserve_customization() {
    let t = fixture();
    let legacy: Value = serde_json::from_str(include_str!("../legacy-site-hooks.json")).unwrap();
    for old in legacy.as_array().unwrap() {
        put(t.path(),"site.toml",format!("[site]\nrepo='mathesis-papers/adapter-fixture'\nbase_url='https://mathesis-papers.github.io/adapter-fixture/'\npost_build={}\nlanguages=['zh','en']\n[site.title]\nen='Preserved title'\n",serde_json::to_string_pretty(old).unwrap()));
        migration::migrate(&layer(), t.path(), "0.8.0").unwrap();
        let first = fs::read(t.path().join("site.toml")).unwrap();
        let cfg = paper::config(&t.path().join("site.toml")).unwrap();
        assert_eq!(cfg["site"]["post_build"], layer().hook().unwrap());
        assert_eq!(cfg["site"]["title"]["en"], "Preserved title");
        assert_eq!(
            cfg["site"]["base_url"],
            "https://papers.trureturing.org/adapter-fixture/"
        );
        migration::migrate(&layer(), t.path(), "0.8.0").unwrap();
        assert_eq!(fs::read(t.path().join("site.toml")).unwrap(), first);
    }
    put(t.path(), "site.toml", "[site]\npost_build=['custom']\n");
    let before = fs::read(t.path().join("site.toml")).unwrap();
    assert!(migration::migrate(&layer(), t.path(), "0.8.0").is_err());
    assert_eq!(fs::read(t.path().join("site.toml")).unwrap(), before);
}
#[test]
fn zenodo_payload_has_original_prefix_files_and_identity_only() {
    let t = fixture();
    let p = paper::projection(&layer(), t.path()).unwrap();
    let out = tempfile::tempdir().unwrap();
    let destination = out.path().join("payload");
    paper::zenodo_payload(t.path(), &destination, "v1", &p).unwrap();
    let files = json(&destination.join("files.json")).unwrap();
    for row in files["files"].as_array().unwrap() {
        let name = row["path"]
            .as_str()
            .unwrap()
            .strip_prefix("files/")
            .unwrap();
        let expected = paper::catalog_bytes(t.path(), name).unwrap();
        assert_eq!(
            fs::read(destination.join(row["path"].as_str().unwrap())).unwrap(),
            expected
        );
        assert_eq!(row["sha256"], hash(&expected));
    }
    let metadata = json(&destination.join("metadata.json")).unwrap();
    assert_eq!(
        metadata["metadata"]["creators"][0]["affiliation"],
        "Fixture affiliation"
    );
    assert!(metadata["metadata"].get("doi").is_none());
    assert!(paper::zenodo_payload(t.path(), &destination, "v1", &p).is_err());
    assert!(!cli(
        t.path(),
        &["zenodo", "--tag", "v1", "--output", "build/refused"]
    )
    .status
    .success());
    assert!(!t.path().join("build/refused").exists());
}
#[test]
fn cli_contracts_do_not_bypass_failures() {
    let t = fixture();
    assert!(cli(t.path(), &["check", "--layout-only"]).status.success());
    assert!(!cli(t.path(), &["tidy"]).status.success());
    assert!(!cli(t.path(), &["check", "--complete", "--layout-only"])
        .status
        .success());
    let out = cli(t.path(), &["runtime-identity"]);
    assert!(out.status.success());
    assert!(matches(
        r"^[a-f0-9]{64}\n$",
        &String::from_utf8_lossy(&out.stdout)
    ));
}

#[test]
fn fill_imports_every_frozen_byte_and_refuses_partial_overwrite() {
    let source = fixture();
    let dest = tempfile::tempdir().unwrap();
    let root = dest.path();
    for name in [
        "template.toml",
        "template-manifest.json",
        ".gitignore",
        "PROJECT.md",
    ] {
        put(root, name, fs::read(source.path().join(name)).unwrap());
    }
    for name in ["tools", "docs", "template.d"] {
        copy_tree(&source.path().join(name), &root.join(name));
    }
    put(root, "site.toml", "[books]\nhide=['example-*']\n");
    for slug in ["example-monograph", "example-primer"] {
        put(root, &format!("books/{slug}/book.toml"), "[book]\n");
    }
    // A combined template already declares its machine registry. Its own rows
    // are preserved when fill records the new publication inputs.
    let template = fs::read_to_string(root.join("template.toml"))
        .unwrap()
        .replace("paths=['tools/'", "paths=['.chrono-harness/','tools/'");
    put(root, "template.toml", template);
    let mut upstream = json(&root.join("template-manifest.json")).unwrap();
    for path in [
        ".chrono-harness/config.json",
        ".chrono-harness/FILEMAP.json",
    ] {
        upstream["files"][path] = v!({});
    }
    save(root, "template-manifest.json", &upstream);
    save(
        root,
        ".chrono-harness/config.json",
        &v!({"registries":{"filemap":".chrono-harness/FILEMAP.json"}}),
    );
    let site_row = v!({"path":"site.toml","owner":"publication","surface":"product","cost":"unmeasured","edges":[{"kind":"test-execution","to":"test:tbook"}]});
    save(
        root,
        ".chrono-harness/FILEMAP.json",
        &v!({"schema_version":2,"files":[site_row,{"path":"docs/layer-mathesis/native/src/paper.rs"}],"execution_plans":{"test:tbook":{}}}),
    );
    assert_eq!(errors(root), "");
    let references = snapshot(&root.join("books"));
    let paper = json(&source.path().join("paper.json")).unwrap();
    let title = paper["work"]["title"].as_str().unwrap();
    let run = || {
        paper::fill(
            &layer(),
            root,
            paper::Fill {
                source: source.path(),
                slug: "adapter-fixture",
                title_zh: title,
                title_en: title,
                repository: "mathesis-papers/adapter-fixture",
                short_slug_reason: None,
            },
        )
    };
    let source_before = snapshot(source.path());
    let registry_path = ".chrono-harness/FILEMAP.json";
    let original_registry = json(&root.join(registry_path)).unwrap();
    let mut duplicate = original_registry.clone();
    duplicate["files"]
        .as_array_mut()
        .unwrap()
        .push(site_row.clone());
    save(root, registry_path, &duplicate);
    let untouched = snapshot(root);
    assert!(run()
        .unwrap_err()
        .to_string()
        .contains("duplicate FILEMAP path"));
    assert_eq!(snapshot(root), untouched);
    save(root, registry_path, &original_registry);
    run().unwrap();
    assert_eq!(source_before, snapshot(source.path()));
    for (name, bytes) in references {
        assert_eq!(fs::read(root.join("books").join(name)).unwrap(), bytes);
    }
    let site = paper::config(&root.join("site.toml")).unwrap();
    assert_eq!(site["books"]["order"], v!(["adapter-fixture"]));
    assert_eq!(
        site["books"]["hide"],
        v!(["example-monograph", "example-primer"])
    );
    let (moves, protected) = layout::tidy(&layer(), root, false, None).unwrap();
    assert!(moves.is_empty() && protected.is_empty());
    let manifest = json(&source.path().join(".mathesis/generated.json")).unwrap();
    for name in strings(&manifest["generated_paths"]).unwrap() {
        assert_eq!(
            paper::catalog_bytes(root, &name).unwrap(),
            paper::catalog_bytes(source.path(), &name).unwrap()
        );
    }
    assert_eq!(
        fs::read(root.join(".mathesis/generated.json")).unwrap(),
        fs::read(source.path().join(".mathesis/generated.json")).unwrap()
    );
    assert_eq!(
        paper::config(&root.join("books/adapter-fixture/book.toml")).unwrap()["outputs"]["pdf"],
        v!(["academic"])
    );
    for name in ["figures", "viz", "films", "slides", "assets"] {
        assert!(root
            .join(format!("books/adapter-fixture/{name}/.gitkeep"))
            .is_file());
    }
    assert_eq!(errors(root), "");
    let filemap = json(&root.join(".chrono-harness/FILEMAP.json")).unwrap();
    let rows = array(&filemap["files"]).unwrap();
    assert_eq!(
        rows.iter().find(|r| r["path"] == "site.toml"),
        Some(&site_row)
    );
    assert_eq!(
        filemap["execution_plans"],
        original_registry["execution_plans"]
    );
    let frozen_source = rows
        .iter()
        .find(|r| r["path"] == "manuscript/source.tex")
        .unwrap();
    assert!(frozen_source.get("verification").is_none());
    let generated_book = rows
        .iter()
        .find(|r| r["path"] == "books/adapter-fixture/book.toml")
        .unwrap();
    assert_eq!(
        generated_book["verification"],
        v!({"role":"data","roots":[]})
    );
    for path in strings(&manifest["generated_paths"])
        .unwrap()
        .into_iter()
        .chain([".mathesis/generated.json", ".mathesis/book.json"].map(String::from))
        .chain(
            snapshot(&root.join("books/adapter-fixture"))
                .into_keys()
                .map(|p| format!("books/adapter-fixture/{p}")),
        )
    {
        let row = rows
            .iter()
            .find(|row| row["path"] == path)
            .unwrap_or_else(|| panic!("missing registered paper input {path}"));
        assert_eq!(row["owner"], "publication");
        assert!(array(&row["edges"])
            .unwrap()
            .iter()
            .any(|e| e["to"] == "test:tbook"));
    }
    let before = snapshot(root);
    assert!(run().is_err());
    assert_eq!(snapshot(root), before);
}

#[test]
fn fill_validates_complete_input_and_collision_set_before_writing() {
    let source = fixture();
    let dest = tempfile::tempdir().unwrap();
    let root = dest.path();
    for name in [
        "template.toml",
        "template-manifest.json",
        ".gitignore",
        "PROJECT.md",
    ] {
        put(root, name, fs::read(source.path().join(name)).unwrap());
    }
    for name in ["tools", "docs", "template.d"] {
        copy_tree(&source.path().join(name), &root.join(name));
    }
    let before = snapshot(root);
    let result = paper::fill(
        &layer(),
        root,
        paper::Fill {
            source: source.path(),
            slug: "adapter-fixture",
            title_zh: "Fixture",
            title_en: "Unrecorded replacement title",
            repository: "mathesis-papers/adapter-fixture",
            short_slug_reason: None,
        },
    );
    assert!(result.is_err());
    assert_eq!(snapshot(root), before);
    put(source.path(), "paper.pdf", "tampered source");
    let result = paper::fill(
        &layer(),
        root,
        paper::Fill {
            source: source.path(),
            slug: "adapter-fixture",
            title_zh: "Fixture",
            title_en: "Structural adapter fixture (no mathematical claim)",
            repository: "mathesis-papers/adapter-fixture",
            short_slug_reason: None,
        },
    );
    assert!(result.is_err());
    assert_eq!(snapshot(root), before);
}
