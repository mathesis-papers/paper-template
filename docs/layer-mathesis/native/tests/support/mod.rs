#![allow(dead_code)]
use mathesis_layer::{layout::Layer, paper, util::*};
use serde_json::{json as v, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
pub fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}
pub fn source_root() -> PathBuf {
    assets().parent().unwrap().parent().unwrap().to_owned()
}
pub fn layer() -> Layer {
    Layer::new(assets()).unwrap()
}
pub fn put(root: &Path, name: &str, bytes: impl AsRef<[u8]>) {
    write(&root.join(name), bytes).unwrap()
}
pub fn save(root: &Path, name: &str, data: &Value) {
    write_json(&root.join(name), data).unwrap()
}
pub fn fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    put(root,"template.toml","[template]\nname='fixture'\nrepo='fixture/template'\nversion='0.8.2'\n[managed]\npaths=['tools/','docs/','.gitignore','template.toml','template-manifest.json']\nexclude=['docs/layer-','docs/project/']\nowned=['books/']\n");
    put(root,"template.d/mathesis.toml","[template]\nname='mathesis'\nrepo='mathesis-papers/paper-template'\nversion='0.8.0'\n[managed]\npaths=['docs/layer-mathesis/']\n");
    put(
        root,
        ".gitignore",
        "build/\n.cache/\n__pycache__/\nnode_modules/\n",
    );
    put(
        root,
        "tools/evidence.py",
        "# Reusable external engine source fixture.\n",
    );
    put(root, "docs/guide.md", "# Machinery fixture\n");
    save(
        root,
        "template-manifest.json",
        &v!({"files":{"template.toml":{},".gitignore":{},"tools/evidence.py":{},"docs/guide.md":{}}}),
    );
    save(root, "template.d/mathesis.manifest.json", &v!({"files":{}}));
    let authors = v!([{"name":"Structural fixture author","affiliation":"Fixture affiliation"}]);
    let work = v!({"work":"adapter-fixture","record":"fixture-record","current_version":1,"repository_name":"adapter-fixture","title":"Structural adapter fixture (no mathematical claim)","authors":authors,"publication":"public","license":"CC-BY-4.0","published_on":"2026-01-02T00:00:00Z","doi":null,"concept_doi":null,"abstract_text":"A software fixture with no mathematical assertion."});
    save(
        root,
        "paper.json",
        &v!({"work":work,"files":{"pdf":{"path":"paper.pdf"},"source":{"path":"manuscript/"}}}),
    );
    put(root,"CITATION.cff","cff-version: 1.2.0\ntitle: \"Structural adapter fixture (no mathematical claim)\"\nversion: \"1\"\nlicense: \"CC-BY-4.0\"\nauthors:\n  - name: \"Structural fixture author\"\n");
    save(
        root,
        "formalization/nodes.json",
        &v!({"nodes":[{"identity":"collected:adapter-fixture:1:fixture","work":"adapter-fixture","record":"fixture-record","version":1,"claim":"fixture","title":work["title"],"authors":work["authors"]}]}),
    );
    put(
        root,
        "paper.pdf",
        b"%PDF-structural-fixture-no-mathematics\n",
    );
    put(root, "LICENSES/CC-BY-4.0.txt", "Fixture licence bytes\n");
    put(
        root,
        "manuscript/source.tex",
        "% Structural software fixture. No mathematical statement.\n",
    );
    put(root, "README.md", "# Frozen catalog fixture\n");
    put(root, "CHANGELOG.md", "# Fixture\n");
    put(root, "CONTRIBUTING.md", "# Fixture participation\n");
    for n in ["LICENSE", "PROJECT.md", "trureturing.lock.json"] {
        put(root, n, "fixture\n");
    }
    let mapping = v!({"book":"adapter-fixture","work":"adapter-fixture","version":1,"titles":{"zh":work["title"],"en":work["title"]},"stage":"skeleton","results":{},"pending_claims":["collected:adapter-fixture:1:fixture"]});
    save(root, ".mathesis/book.json", &mapping);
    put(root,"site.toml",format!("[site]\nrepo='mathesis-papers/adapter-fixture'\nbase_url='https://papers.trureturing.org/adapter-fixture/'\nlanguages=['zh','en']\npost_build={}\n[site.title]\nzh={}\nen={}\n[books]\norder=['adapter-fixture']\nhide=[]\n",serde_json::to_string(&layer().hook().unwrap()).unwrap(),work["title"],work["title"]));
    put(root,"books/adapter-fixture/book.toml",format!("[book]\nversion='1'\nauthors=['Structural fixture author']\nlicense='CC-BY-4.0'\neditions=['zh','en']\n[book.title]\nzh={}\nen={}\n[mathesis]\nwork='adapter-fixture'\nversion=1\nsource_title={}\n",work["title"],work["title"],work["title"]));
    for lang in ["zh", "en"] {
        put(
            root,
            &format!("books/adapter-fixture/{lang}/README.md"),
            "# Structural fixture\n",
        );
        put(
            root,
            &format!("books/adapter-fixture/{lang}/SUMMARY.md"),
            "# Summary\n\n[Fixture](README.md)\n",
        );
    }
    for n in ["figures", "viz", "films", "slides", "assets"] {
        put(root, &format!("books/adapter-fixture/{n}/.gitkeep"), "");
    }
    save(
        root,
        "books/adapter-fixture/viz/visualizations.json",
        &v!({"version":1,"visualizations":[]}),
    );
    let names = [
        "paper.json",
        "CITATION.cff",
        "formalization/nodes.json",
        "paper.pdf",
        "LICENSES/CC-BY-4.0.txt",
        "manuscript/source.tex",
        "README.md",
        "CHANGELOG.md",
        "CONTRIBUTING.md",
    ];
    let mut hashes = serde_json::Map::new();
    for name in names {
        hashes.insert(name.into(), v!(digest(&root.join(name)).unwrap()));
    }
    save(
        root,
        ".mathesis/generated.json",
        &v!({"generated_paths":names,"sha256":hashes,"snapshot_identity":"a".repeat(64),"generator_version":"structural-test"}),
    );
    paper::front(root).unwrap();
    temp
}
pub fn errors(root: &Path) -> String {
    match mathesis_layer::layout::issues(&layer(), root) {
        Ok(issues) => issues
            .iter()
            .map(|(n, r)| format!("{n}: {r}"))
            .collect::<Vec<_>>()
            .join("\n"),
        Err(e) => e.to_string(),
    }
}
pub fn snapshot(root: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    entries(root)
        .unwrap()
        .into_iter()
        .filter(|p| p.is_file() && !p.components().any(|c| c.as_os_str() == ".git"))
        .map(|p| {
            (
                p.strip_prefix(root).unwrap().to_string_lossy().to_string(),
                fs::read(p).unwrap(),
            )
        })
        .collect()
}
pub fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mathesis-layer"))
        .arg("--root")
        .arg(root)
        .arg("--layer-assets")
        .arg(assets())
        .args(args)
        .output()
        .unwrap()
}
pub fn command_ok(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}
pub fn copy_tree(source: &Path, dest: &Path) {
    fs::create_dir_all(dest).unwrap();
    for path in entries(source).unwrap() {
        let name = path.strip_prefix(source).unwrap();
        if name.components().any(|c| {
            ["__pycache__", "target", ".cache"]
                .iter()
                .any(|s| c.as_os_str() == *s)
        }) {
            continue;
        }
        let target = dest.join(name);
        if path.is_file() {
            // Create parents only for copied files. Otherwise an ignored cache
            // can leave an untracked empty directory in the installed snapshot.
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::copy(&path, &target).unwrap();
        }
    }
}
pub fn install_external_engine(root: &Path) {
    // Remove this suite's two placeholder machinery files before installing
    // the real external engine inventory.
    for name in ["tools/evidence.py", "docs/guide.md"] {
        let path = root.join(name);
        if path.is_file() {
            fs::remove_file(path).unwrap();
        }
    }

    let source = std::env::var_os("MATHESIS_TEST_UPSTREAM")
        .map(PathBuf::from)
        .unwrap_or_else(source_root);
    copy_tree(&source.join("tools"), &root.join("tools"));
    copy_tree(&source.join("theme"), &root.join("theme"));
    for n in ["tbook", "template.toml", "template-manifest.json"] {
        fs::copy(source.join(n), root.join(n)).unwrap();
    }
    copy_tree(&assets(), &root.join("docs/layer-mathesis"));
    copy_tree(&source_root().join("template.d"), &root.join("template.d"));
}
