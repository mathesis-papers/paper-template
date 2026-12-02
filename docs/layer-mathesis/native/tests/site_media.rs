#![allow(unexpected_cfgs)]
#[cfg(verus_keep_ghost)]
#[path = "../src/site.rs"]
mod site;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(test)]
mod support;
#[cfg(test)]
use mathesis_layer::{history, media, paper, site, util::*};
#[cfg(test)]
use serde_json::{json as v, Value};
#[cfg(test)]
use std::{fs, process::Command};
#[cfg(test)]
use support::*;
#[cfg_attr(verus_keep_ghost, verus_spec(requires actual))]
fn expect_allowed(actual: bool) {
    assert!(actual);
}

#[cfg_attr(not(verus_keep_ghost), test)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
fn existing_reading_page_requires_positive_ownership() {
    expect_allowed(site::can_replace_reading_page(true, None, "redirect"));
    expect_allowed(site::can_replace_reading_page(
        false,
        Some("catalogue"),
        "catalogue",
    ));
    expect_allowed(!site::can_replace_reading_page(
        false,
        Some("catalogue"),
        "edited",
    ));
    expect_allowed(!site::can_replace_reading_page(false, None, "unregistered"));
}

#[cfg(test)]
fn built(root: &std::path::Path) -> (tempfile::TempDir, Value) {
    let out = tempfile::tempdir().unwrap();
    let manifest = v!({"schema":"trureturing-books.site.v1","site":{"repo":"mathesis-papers/adapter-fixture"},"books":[{"slug":"adapter-fixture","editions":[{"lang":"en","html":"adapter-fixture/en/"},{"lang":"zh","html":null}],"files":[],"media":{"viz":["step-triangle"],"films":[]}}]});
    put(out.path(), "adapter-fixture/index.html", "book landing");
    save(out.path(), "manifest.json", &manifest);
    put(out.path(), "index.html", "original index");
    assert!(root.join("paper.json").is_file());
    (out, manifest)
}
#[test]
fn materials_use_only_real_nonempty_outputs_and_stable_order() {
    let t = fixture();
    let (out, mut manifest) = built(t.path());
    put(out.path(), "adapter-fixture/en/index.html", "reading");
    put(
        out.path(),
        "adapter-fixture/viz/step-triangle/index.html",
        "visualization",
    );
    for (kind, suffix) in [("slides-pdf", ""), ("slides-notes-pdf", "-notes")] {
        let name = format!("adapter-fixture/slides/seminar/seminar-en{suffix}.pdf");
        put(out.path(), &name, b"built slide bytes");
        manifest["books"][0]["files"]
            .as_array_mut()
            .unwrap()
            .push(v!({"kind":kind,"path":name,"variant":"seminar","lang":"en"}));
    }
    save(out.path(), "manifest.json", &manifest);
    let first = site::emit(t.path(), out.path()).unwrap();
    let bytes = fs::read(out.path().join("mathesis-materials.json")).unwrap();
    assert_eq!(first["reading"].as_object().unwrap().len(), 1);
    assert!(first["slides"][0]["pdf_url"]
        .as_str()
        .unwrap()
        .ends_with("seminar-en.pdf"));
    assert!(first["slides"][0]["notes_url"]
        .as_str()
        .unwrap()
        .ends_with("seminar-en-notes.pdf"));
    assert_eq!(first["visualizations"].as_array().unwrap().len(), 1);
    assert!(fs::read_to_string(out.path().join("index.html"))
        .unwrap()
        .contains("0;url=adapter-fixture/"));
    assert_eq!(
        fs::read_to_string(out.path().join("adapter-fixture/index.html")).unwrap(),
        "book landing"
    );
    site::emit(t.path(), out.path()).unwrap();
    assert_eq!(
        fs::read(out.path().join("mathesis-materials.json")).unwrap(),
        bytes
    );
    put(out.path(), "adapter-fixture/en/index.html", "");
    assert_eq!(site::emit(t.path(), out.path()).unwrap()["reading"], v!({}));
}

#[test]
fn paper_target_panel_keeps_source_kind_and_exact_evidence_links() {
    let t = fixture();
    let (out, _) = built(t.path());
    let landing = "adapter-fixture/index.html";
    put(
        out.path(),
        landing,
        "<html><main>Existing book</main></html>",
    );
    let source = v!({"revision":"a".repeat(40), "path":"manuscript/a#b.tex", "sha256":"c".repeat(64),
        "locator":"§1", "authors":["Source <author>"], "prior_credit":"Fixture source"});
    let reading = v!({"en":{"title":"Fixture <one>", "statement":"x < y", "value":"Scope"},
        "zh":{"title":"测试", "statement":"命题", "value":"意义"}});
    let row = |kind, state| {
        v!({"kind":kind, "state":state, "source":source, "reading":reading,
            "target_digest":"b".repeat(64)})
    };
    let mut registry = v!({"schema":"mathesis.paper-targets.v1",
        "repository":"mathesis-papers/adapter-fixture", "branch":"main",
        "targets":{"written":row("written-result", "ready"), "question":row("open-question", "preparing")}});
    save(t.path(), "lean/targets.json", &registry);
    let materials = site::emit(t.path(), out.path()).unwrap();
    assert_eq!(materials["formalization_requests"], v!([]));
    let html = fs::read_to_string(out.path().join(landing)).unwrap();
    assert!(html.contains("Written result"));
    assert!(html.contains("Open question in the source"));
    assert!(html.contains("Fixture &lt;one&gt;"));
    assert!(html.contains("x &lt; y"));
    assert!(html.contains("manuscript/a%23b.tex"));
    assert!(html.contains("target=mathesis-papers%2Fadapter-fixture%2Fwritten"));
    assert!(html.contains("lean/proofs/written/"));
    assert!(!html.contains("lean/proofs/question/"));
    assert!(!html.contains("Verified in Lean"));
    assert!(!html.contains("Main target"));

    registry["primary"] = v!("written");
    save(t.path(), "lean/targets.json", &registry);
    site::emit(t.path(), out.path()).unwrap();
    let html = fs::read_to_string(out.path().join(landing)).unwrap();
    assert!(html.contains("Main target"));
    assert!(
        html.find("paper-target-written").unwrap() < html.find("paper-target-question").unwrap()
    );
    assert_eq!(html.matches("id=\"paper-proof-targets\"").count(), 1);
    assert!(html.contains("Existing book"));

    registry["targets"]["written"]["source"]["path"] = v!("../source.tex");
    save(t.path(), "lean/targets.json", &registry);
    let before = snapshot(out.path());
    assert!(site::emit(t.path(), out.path()).is_err());
    assert_eq!(snapshot(out.path()), before);

    fs::remove_file(t.path().join("lean/targets.json")).unwrap();
    site::emit(t.path(), out.path()).unwrap();
    assert_eq!(
        fs::read_to_string(out.path().join(landing)).unwrap(),
        "<html><main>Existing book</main></html>",
    );
}

#[test]
fn malformed_selected_sites_fail_before_output_changes() {
    let t = fixture();
    let (out, manifest) = built(t.path());
    for failure in ["extra", "schema", "repo", "path", "landing"] {
        let mut bad = manifest.clone();
        match failure {
            "extra" => {
                let duplicate = bad["books"][0].clone();
                bad["books"].as_array_mut().unwrap().push(duplicate)
            }
            "schema" => bad["schema"] = v!("invalid"),
            "repo" => bad["site"]["repo"] = v!("invalid"),
            "path" => bad["books"][0]["editions"][0]["html"] = v!("../outside/"),
            "landing" => {
                fs::remove_file(out.path().join("adapter-fixture/index.html")).unwrap();
            }
            _ => unreachable!(),
        };
        save(out.path(), "manifest.json", &bad);
        let before = snapshot(out.path());
        assert!(site::emit(t.path(), out.path()).is_err(), "{failure}");
        assert_eq!(snapshot(out.path()), before);
        put(out.path(), "adapter-fixture/index.html", "book landing");
    }
}
#[test]
fn video_registry_exposes_built_downloads_and_keeps_pending_outputs_absent() {
    let t = fixture();
    let (out, mut manifest) = built(t.path());
    manifest["books"][0]["media"]["films"] = v!(["001-parity"]);
    save(out.path(), "manifest.json", &manifest);
    put(
        out.path(),
        "adapter-fixture/films/index.html",
        "film page fixture",
    );
    let mut films = v!({"book":"adapter-fixture","films":[{"id":"001-parity","title":"Why parity matters","built":true,"videos":{"narrated_720p":"001-parity/film.mp4","cover":"001-parity/cover.jpg"},"poster":"001-parity/poster.jpg"}]});
    save(out.path(), "adapter-fixture/films/films.json", &films);
    assert_eq!(site::emit(t.path(), out.path()).unwrap()["videos"], v!([]));
    put(
        out.path(),
        "adapter-fixture/films/001-parity/film.mp4",
        b"\0\0\0\x18ftypmp42",
    );
    let videos = site::emit(t.path(), out.path()).unwrap()["videos"].clone();
    assert_eq!(videos[0]["id"], "001-parity-narrated_720p");
    assert_eq!(videos[0]["title"], "Why parity matters");
    assert!(videos[0]["poster_url"].is_null());
    for variant in ["narrated", "music_only", "music_only_720p"] {
        films["films"][0]["videos"] = v!({variant:"001-parity/film.mp4"});
        save(out.path(), "adapter-fixture/films/films.json", &films);
        assert_eq!(
            site::emit(t.path(), out.path()).unwrap()["videos"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }
    films["films"][0]["videos"] = v!({"unsupported":"001-parity/film.mp4"});
    save(out.path(), "adapter-fixture/films/films.json", &films);
    assert!(site::emit(t.path(), out.path()).is_err());
    films["films"][0]["built"] = v!(false);
    save(out.path(), "adapter-fixture/films/films.json", &films);
    assert_eq!(site::emit(t.path(), out.path()).unwrap()["videos"], v!([]));
}
#[test]
fn requests_are_selected_book_uses_with_no_proof_status() {
    let t = fixture();
    let (out, mut manifest) = built(t.path());
    manifest["formalization_requests"] = v!([{"request":"https://github.com/the-omega-institute/trureturing-requests/issues/2","uses":[{"book":"adapter-fixture","id":"fixture","source":"Theorem 1 (thm:main)"},{"book":"other","source":"Lemma 9"}]},{"request":"https://github.com/the-omega-institute/trureturing-requests/issues/3","uses":[{"book":"other","source":"Lemma 2"}]}]);
    save(out.path(), "manifest.json", &manifest);
    let requests = site::emit(t.path(), out.path()).unwrap()["formalization_requests"].clone();
    assert_eq!(
        requests,
        v!([{"label":"Theorem 1","url":"https://github.com/the-omega-institute/trureturing-requests/issues/2"}])
    );
    assert!(requests[0].get("status").is_none());
    let mut mapping = json(&t.path().join(".mathesis/book.json")).unwrap();
    mapping["results"] = v!({"fixture":{"comparison_verdict":"none","formalization_request":{"label":"Unbadged source result","url":"https://github.com/the-omega-institute/trureturing-requests/issues/24"}}});
    save(t.path(), ".mathesis/book.json", &mapping);
    let result = site::emit(t.path(), out.path()).unwrap();
    assert!(result["doi"].is_null());
    assert_eq!(
        result["formalization_requests"].as_array().unwrap().len(),
        2
    );
}
#[test]
fn migrated_collection_keeps_history_downloads_and_reading_addresses() {
    let t = fixture();
    let (out, mut manifest) = built(t.path());
    let name = "versions/v1/paper.pdf";
    put(t.path(), name, "old snapshot");
    save(
        t.path(),
        history::HISTORY,
        &v!({"schema":"mathesis.collection-history.v1","work":"adapter-fixture","source_commit":"a".repeat(40),"sha256":{name:digest(&t.path().join(name)).unwrap()}}),
    );
    let mut paper = json(&t.path().join("paper.json")).unwrap();
    paper["files"]["source"]["original_path"] = v!("manuscript/original-source.archive");
    save(t.path(), "paper.json", &paper);
    put(
        t.path(),
        "manuscript/original-source.archive",
        "original source",
    );
    let mut generated = json(&t.path().join(".mathesis/generated.json")).unwrap();
    generated["sha256"]["manuscript/original-source.archive"] =
        v!(digest(&t.path().join("manuscript/original-source.archive")).unwrap());
    save(t.path(), ".mathesis/generated.json", &generated);
    put(out.path(), "adapter-fixture/en/index.html", "reading");
    put(out.path(), "en/index.html", "localized library catalogue");
    manifest["localized_catalogue_sha256"] =
        v!({"en": digest(&out.path().join("en/index.html")).unwrap()});
    save(out.path(), "manifest.json", &manifest);
    for _ in 0..2 {
        let materials = site::emit(t.path(), out.path()).unwrap();
        assert_eq!(
            fs::read_to_string(out.path().join(name)).unwrap(),
            "old snapshot"
        );
        assert_eq!(
            fs::read(out.path().join("paper.pdf")).unwrap(),
            fs::read(t.path().join("paper.pdf")).unwrap()
        );
        assert_eq!(
            fs::read_to_string(out.path().join("source.archive")).unwrap(),
            "original source"
        );
        assert!(fs::read_to_string(out.path().join("en/index.html"))
            .unwrap()
            .contains("../adapter-fixture/en/"));
        assert!(materials.get("receipt").is_none());
    }
    put(out.path(), "en/index.html", "unrelated content");
    let before = snapshot(out.path());
    assert!(site::emit(t.path(), out.path()).is_err());
    assert_eq!(snapshot(out.path()), before);
}
#[cfg(test)]
fn publication(root: &std::path::Path, published: &Value) {
    let record = "versions/v1/publication/paper.json";
    save(root, record, published);
    put(
        root,
        "versions/v1/publication/source.archive",
        "frozen archive",
    );
    fs::copy(
        root.join("paper.pdf"),
        root.join("versions/v1/publication/paper.pdf"),
    )
    .unwrap();
    let hashes: serde_json::Map<String, Value> = [
        record,
        "versions/v1/publication/paper.pdf",
        "versions/v1/publication/source.archive",
    ]
    .into_iter()
    .map(|name| (name.into(), v!(digest(&root.join(name)).unwrap())))
    .collect();
    save(
        root,
        history::HISTORY,
        &v!({"schema":"mathesis.collection-history.v1","work":"adapter-fixture","source_commit":"a".repeat(40),"sha256":hashes}),
    );
}
#[test]
fn extracted_projection_keeps_publication_bytes_separate_and_uses_verified_repo_alias() {
    let t = fixture();
    let root = t.path();
    let (out, mut manifest) = built(root);
    let mut current = json(&root.join("paper.json")).unwrap();
    current["files"]["source"]["sha256"] = v!(hash(b"frozen archive"));
    save(root, "paper.json", &current);
    let mut generated = json(&root.join(".mathesis/generated.json")).unwrap();
    generated["sha256"]["paper.json"] = v!(digest(&root.join("paper.json")).unwrap());
    save(root, ".mathesis/generated.json", &generated);
    let mut published = current.clone();
    published["work"]["repository_name"] = v!("10.5281-zenodo.123");
    published["work"]["doi"] = v!("10.5281/zenodo.124");
    published["files"]["source"]["path"] = v!("source.archive");
    publication(root, &published);
    let site_config = fs::read_to_string(root.join("site.toml"))
        .unwrap()
        .replace(
            "mathesis-papers/adapter-fixture",
            "mathesis-papers/10.5281-zenodo.123",
        )
        .replace(
            "https://papers.trureturing.org/adapter-fixture/",
            "https://papers.trureturing.org/10.5281-zenodo.123/",
        );
    put(root, "site.toml", site_config);
    assert_eq!(paper::projection(&layer(), root).unwrap().paper, current);
    history::repository(root, &current["work"], "mathesis-papers/10.5281-zenodo.123").unwrap();
    manifest["site"]["repo"] = v!("mathesis-papers/10.5281-zenodo.123");
    save(out.path(), "manifest.json", &manifest);
    put(out.path(), "adapter-fixture/en/index.html", "reading");
    let before = snapshot(root);
    for _ in 0..2 {
        let materials = site::emit(root, out.path()).unwrap();
        assert_eq!(
            materials["repository_url"],
            "https://github.com/mathesis-papers/10.5281-zenodo.123"
        );
        assert_eq!(
            materials["reading"]["en"],
            "https://papers.trureturing.org/10.5281-zenodo.123/adapter-fixture/en/"
        );
        assert!(materials["doi"].is_null());
        assert!(!out.path().join("source.archive").exists());
        assert_eq!(
            fs::read(out.path().join("paper.pdf")).unwrap(),
            before["paper.pdf"]
        );
        for name in object(&json(&root.join(history::HISTORY)).unwrap()["sha256"])
            .unwrap()
            .keys()
        {
            assert_eq!(fs::read(out.path().join(name)).unwrap(), before[name]);
        }
        assert_eq!(snapshot(root), before);
    }
    // A declared original must still exist and match its frozen hash.
    current["files"]["source"]["original_path"] = v!("manuscript/original-source.archive");
    save(root, "paper.json", &current);
    let before = snapshot(out.path());
    assert!(site::emit(root, out.path()).is_err());
    assert_eq!(snapshot(out.path()), before);
}
#[test]
fn historical_registration_emits_independent_canonical_materials_and_refuses_unproven_routes() {
    let t = fixture();
    let root = t.path();
    let (out, manifest) = built(root);
    let current = json(&root.join("paper.json")).unwrap();
    let mut published = current.clone();
    published["work"]["repository_name"] = v!("10.5281-zenodo.123");
    publication(root, &published);
    let original_config = fs::read_to_string(root.join("site.toml")).unwrap();
    put(
        root,
        "site.toml",
        original_config.replace(
            "https://papers.trureturing.org/adapter-fixture/",
            "https://papers.trureturing.org/10.5281-zenodo.123/",
        ),
    );
    put(
        out.path(),
        "adapter-fixture/en/index.html",
        "English reading",
    );
    let before = snapshot(root);
    for _ in 0..2 {
        let materials = site::emit(root, out.path()).unwrap();
        assert_eq!(
            materials["repository_url"],
            "https://github.com/mathesis-papers/10.5281-zenodo.123"
        );
        assert_eq!(
            materials["site_url"],
            "https://papers.trureturing.org/10.5281-zenodo.123/"
        );
        assert_eq!(
            materials["reading"]["en"],
            "https://papers.trureturing.org/10.5281-zenodo.123/adapter-fixture/en/"
        );
        assert_eq!(json(&out.path().join("manifest.json")).unwrap(), manifest);
        assert_eq!(snapshot(root), before);
    }
    for base in [
        "https://foreign.example/10.5281-zenodo.123/",
        "https://papers.trureturing.org/foreign/",
        "https://papers.trureturing.org/10.5281-zenodo.123/?q=1",
        "https://papers.trureturing.org/../",
    ] {
        put(
            root,
            "site.toml",
            original_config.replace("https://papers.trureturing.org/adapter-fixture/", base),
        );
        let before = snapshot(out.path());
        assert!(site::emit(root, out.path()).is_err(), "{base}");
        assert_eq!(snapshot(out.path()), before);
    }
    put(root, "site.toml", before["site.toml"].clone());
    for field in ["work", "current_version"] {
        let mut foreign = published.clone();
        foreign["work"][field] = if field == "work" {
            v!("foreign")
        } else {
            v!(2)
        };
        publication(root, &foreign);
        let before = snapshot(out.path());
        assert!(site::emit(root, out.path()).is_err());
        assert_eq!(snapshot(out.path()), before);
    }
}
#[test]
fn publication_alias_requires_exact_work_version_inventory_and_bytes() {
    for failure in ["absent", "work", "version", "unlisted", "bytes", "repo"] {
        let t = fixture();
        let root = t.path();
        let (out, mut manifest) = built(root);
        let mut published = json(&root.join("paper.json")).unwrap();
        published["work"]["repository_name"] = v!("renamed-fixture");
        if failure == "work" {
            published["work"]["work"] = v!("other-work");
        }
        if failure == "version" {
            published["work"]["current_version"] = v!(2);
        }
        if failure != "absent" {
            publication(root, &published);
        }
        if failure == "bytes" {
            put(
                root,
                "versions/v1/publication/source.archive",
                "changed archive",
            );
        }
        if failure == "unlisted" {
            let mut history = json(&root.join(history::HISTORY)).unwrap();
            history["sha256"]
                .as_object_mut()
                .unwrap()
                .remove("versions/v1/publication/paper.json");
            save(root, history::HISTORY, &history);
        }
        let repo = if failure == "repo" {
            "unrecorded-repo"
        } else {
            "renamed-fixture"
        };
        let site_config = fs::read_to_string(root.join("site.toml")).unwrap().replace(
            "mathesis-papers/adapter-fixture",
            &format!("mathesis-papers/{repo}"),
        );
        put(root, "site.toml", site_config);
        manifest["site"]["repo"] = v!(format!("mathesis-papers/{repo}"));
        save(out.path(), "manifest.json", &manifest);
        let before = snapshot(out.path());
        assert!(site::emit(root, out.path()).is_err(), "{failure}");
        assert_eq!(snapshot(out.path()), before, "{failure}");
    }
}
#[cfg(unix)]
#[test]
fn media_symlink_and_published_symlink_paths_are_rejected() {
    #[cfg(test)]
    use std::os::unix::fs::symlink;
    let t = fixture();
    let (out, _) = built(t.path());
    let other = tempfile::tempdir().unwrap();
    put(other.path(), "index.html", "private external page");
    symlink(other.path(), out.path().join("adapter-fixture/en")).unwrap();
    assert!(site::emit(t.path(), out.path()).is_err());
}
#[cfg(test)]
const PAGE: &str = include_str!("fixtures/film-page.html");
#[cfg(test)]
fn work() -> Value {
    v!({"authors":[{"name":"First & Co"},{"name":"Second"}],"license":"CC-BY-4.0"})
}
#[test]
fn film_copy_preserves_players_languages_evidence_and_script_bytes() {
    let updated = media::adapt_film_page(PAGE, &work()).unwrap();
    for literal in [
        "<video controls poster=\"001-demo/poster.jpg\">",
        "<source src=\"001-demo/narrated.mp4\" type=\"video/mp4\">",
        "<button data-lang-set=\"en\" aria-pressed=\"false\">EN</button>",
        "href=\"001-demo/narrated.mp4\" download",
        "id=\"001-demo\"",
        "https://github.com/project/proof/blob/pinned/Theorem.lean#L37",
        "<code>Exact.result</code>",
        "<script src=\"assets/films.js\"></script>",
        "<span class=\"dur\">2:45</span>",
    ] {
        assert!(updated.contains(literal), "{literal}");
    }
    for removed in [
        "INTERNAL",
        "Canvas implementation",
        "./tbook",
        "Released yesterday",
        "PIN",
        "FILMS 1",
    ] {
        assert!(!updated.contains(removed), "{removed}");
    }
    assert!(updated.contains("First &amp; Co · Second"));
    assert!(updated.contains("<details class=\"lean\"><summary>"));
    assert!(updated.contains("English narration · Chinese and English subtitles"));
    assert!(updated.contains("AI narration when relevant"));
    assert_eq!(media::adapt_film_page(&updated, &work()).unwrap(), updated);
    assert_eq!(
        media::adapt_film_page("<h1>Other page</h1>", &work()).unwrap(),
        "<h1>Other page</h1>"
    );
}
#[test]
fn ambiguous_film_metadata_is_not_fabricated() {
    for bad in [
        PAGE.replace("<span class=\"dur\">2:45</span>", ""),
        PAGE.replace("<h4>Frozen sources</h4>", ""),
    ] {
        assert!(media::adapt_film_page(&bad, &work()).is_err());
    }
    let raw = "<script>const a = '<p class=\"kicker\">fake</p>'; const b = '>';</script>";
    let page = PAGE.replace("</head>", &format!("{raw}</head>"));
    assert!(media::adapt_film_page(&page, &work())
        .unwrap()
        .contains(raw));
}
#[test]
fn inherited_hook_skips_absent_layer_and_mapping_without_reading_bad_manifest() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let out = tempfile::tempdir().unwrap();
    put(out.path(), "index.html", "unchanged");
    put(out.path(), "manifest.json", "invalid JSON not read on skip");
    let command = layer().hook().unwrap();
    let args: Vec<_> = command
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let before = snapshot(out.path());
    let result = Command::new(args[0])
        .args(&args[1..])
        .current_dir(root)
        .env("TBOOK_SITE_OUT", out.path())
        .env("TBOOK_ROOT", source_root())
        .output()
        .unwrap();
    assert!(command_ok(result).contains("layer launcher is absent"));
    assert_eq!(snapshot(out.path()), before);
    put(root, "docs/layer-mathesis/mathesis", "");
    assert!(site::post_build(root, out.path()).unwrap().is_none());
    assert_eq!(snapshot(out.path()), before);
}
#[test]
fn actual_bootstrap_uses_cwd_instead_of_stale_tbook_root() {
    let t = fixture();
    copy_tree(&assets(), &t.path().join("docs/layer-mathesis"));
    let (out, mut manifest) = built(t.path());
    let args = layer().hook().unwrap();
    let args: Vec<_> = args
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let call = || {
        Command::new(args[0])
            .args(&args[1..])
            .current_dir(t.path())
            .env("MATHESIS_LAYER_BIN", env!("CARGO_BIN_EXE_mathesis-layer"))
            .env("MATHESIS_LAYER_NO_BUILD", "1")
            .env("TBOOK_SITE_OUT", out.path())
            .env("TBOOK_ROOT", source_root())
            .output()
            .unwrap()
    };
    command_ok(call());
    assert_eq!(
        json(&out.path().join("mathesis-materials.json")).unwrap()["work"],
        "adapter-fixture"
    );
    manifest["books"][0]["slug"] = v!("other");
    save(out.path(), "manifest.json", &manifest);
    let before = snapshot(out.path());
    assert!(command_ok(call()).contains("absent from site manifest"));
    assert_eq!(snapshot(out.path()), before);
    manifest["books"][0]["slug"] = v!("adapter-fixture");
    manifest["schema"] = v!("invalid");
    save(out.path(), "manifest.json", &manifest);
    assert!(!call().status.success());
    assert_eq!(
        json(&out.path().join("mathesis-materials.json")).unwrap()["work"],
        "adapter-fixture"
    );
}
