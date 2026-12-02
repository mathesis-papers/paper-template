use crate::{
    book, history,
    layout::{self, Layer},
    proof, requests,
    util::*,
};
use serde_json::{json as value, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
pub const REQUIRED: [&str; 5] = [
    "paper.json",
    "CITATION.cff",
    "formalization/nodes.json",
    "paper.pdf",
    "LICENSES/CC-BY-4.0.txt",
];
// A durable framing byte sequence used by existing catalog consumers, not executable Python.
pub const FRONT_MARKER: &[u8] =
    b"\n<!-- Mathesis generated repository guide; refresh with paper.py front. -->\n";
pub fn catalog_bytes(root: &Path, name: &str) -> Result<Vec<u8>> {
    let mut bytes = fs::read(safe(root, name)?)?;
    if name == "README.md" {
        if let Some(i) = bytes
            .windows(FRONT_MARKER.len())
            .position(|w| w == FRONT_MARKER)
        {
            bytes.truncate(i);
        }
    }
    Ok(bytes)
}
pub fn config(path: &Path) -> Result<Value> {
    Ok(serde_json::to_value(toml::from_str::<toml::Value>(
        &fs::read_to_string(path)?,
    )?)?)
}
pub fn citation(path: &Path) -> Result<Value> {
    let mut result = serde_json::Map::new();
    let mut authors = vec![];
    for line in fs::read_to_string(path)?.lines() {
        if let Some(v) = line.strip_prefix("  - name: ") {
            authors.push(serde_json::from_str::<Value>(v)?);
        } else if line != "authors:" {
            let (key, v) = line
                .split_once(": ")
                .ok_or_else(|| invalid("CFF is not sdk/catalog scalar/name output"))?;
            require(
                !line.starts_with(' '),
                "CFF is not sdk/catalog scalar/name output",
            )?;
            result.insert(
                key.to_owned(),
                if v.starts_with('"') {
                    serde_json::from_str(v)?
                } else {
                    value!(v)
                },
            );
        }
    }
    result.insert("authors".into(), value!(authors));
    Ok(Value::Object(result))
}
#[derive(Debug)]
pub struct Projection {
    pub paper: Value,
    pub nodes: Vec<Value>,
    pub manifest: Value,
}
pub fn projection(layer: &Layer, root: &Path) -> Result<Projection> {
    let manifest = json(&safe(root, ".mathesis/generated.json")?)?;
    let names = strings(&manifest["generated_paths"])?;
    let hashes = object(&manifest["sha256"])?;
    require(
        names.len() == names.iter().collect::<BTreeSet<_>>().len()
            && names.iter().collect::<BTreeSet<_>>() == hashes.keys().collect(),
        "generated paths/hash keys differ",
    )?;
    require(
        REQUIRED.iter().all(|n| hashes.contains_key(*n)),
        "generated manifest omits required paper files",
    )?;
    require(
        names.iter().any(|n| n.starts_with("manuscript/")),
        "frozen manuscript is absent",
    )?;
    require(
        manifest["generator_version"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
            && matches(r"^[a-f0-9]{64}$", string(&manifest["snapshot_identity"])?),
        "missing catalog generator/snapshot identity",
    )?;
    let rules = layer.rules()?;
    for name in &names {
        require(
            layout::catalog_path(name, &rules),
            format!("{name}: zone 1 unexpected catalog output"),
        )?;
        let p = safe(root, name)?;
        require(
            p.is_file() && hash(&catalog_bytes(root, name)?) == string(&hashes[name])?,
            format!("generated hash mismatch: {name}"),
        )?;
    }
    for directory in ["manuscript", "formalization", "verification", "LICENSES"] {
        for p in entries(&root.join(directory))? {
            if p.is_file() {
                require(
                    hashes
                        .contains_key(&p.strip_prefix(root).unwrap().to_string_lossy().to_string()),
                    format!("unlisted generated file: {}", p.display()),
                )?;
            }
        }
    }
    let paper = json(&root.join("paper.json"))?;
    let work = &paper["work"];
    require(
        work["publication"] == "public" && work["license"] == "CC-BY-4.0",
        "paper is outside publication scope",
    )?;
    require(
        work["current_version"].as_u64().is_some_and(|n| n > 0),
        "paper has no current version",
    )?;
    let authors = array(&work["authors"])?;
    require(
        !string(&work["title"])?.is_empty()
            && !authors.is_empty()
            && authors
                .iter()
                .all(|a| a["name"].as_str().is_some_and(|s| !s.is_empty())),
        "paper identity is incomplete",
    )?;
    let pdf = &paper["files"]["pdf"];
    require(pdf["path"] == "paper.pdf", "unexpected PDF path")?;
    let pdf_digest = digest(&root.join("paper.pdf"))?;
    for key in ["sha256", "public_sha256"] {
        if pdf[key].as_str().is_some_and(|s| !s.is_empty()) {
            require(pdf[key] == pdf_digest, format!("paper PDF {key} differs"))?;
        }
    }
    if !pdf["bytes"].is_null() {
        require(
            pdf["bytes"].as_u64() == Some(fs::metadata(root.join("paper.pdf"))?.len()),
            "paper PDF size differs",
        )?;
    }
    require(
        paper["files"]["source"]["path"] == "manuscript/",
        "unexpected source path",
    )?;
    let cff = citation(&root.join("CITATION.cff"))?;
    let names: Vec<_> = authors.iter().map(|a| a["name"].clone()).collect();
    for (key, expected) in [
        ("title", work["title"].clone()),
        ("version", value!(work["current_version"].to_string())),
        ("license", work["license"].clone()),
        ("authors", value!(names)),
        ("doi", work["doi"].clone()),
    ] {
        require(
            cff[key] == expected,
            format!("CITATION.cff {key} differs from paper.json"),
        )?;
    }
    let nodes = array(&json(&root.join("formalization/nodes.json"))?["nodes"])?.clone();
    let mut ids = BTreeSet::new();
    for node in &nodes {
        let id = format!(
            "collected:{}:{}:{}",
            string(&work["work"])?,
            work["current_version"],
            string(&node["claim"])?
        );
        require(
            node["identity"] == id && ids.insert(id.clone()),
            "node identity is wrong or duplicated",
        )?;
        require(
            node["work"] == work["work"]
                && node["record"] == work["record"]
                && node["version"] == work["current_version"],
            format!("node belongs to another paper/version: {id}"),
        )?;
        require(
            node["title"] == work["title"] && node["authors"] == work["authors"],
            format!("node identity metadata differs: {id}"),
        )?;
    }
    Ok(Projection {
        paper,
        nodes,
        manifest,
    })
}
pub fn front_bytes(root: &Path) -> Result<Vec<u8>> {
    let paper = json(&root.join("paper.json"))?;
    let mapping = json(&root.join(".mathesis/book.json"))?;
    let selected = string(&mapping["book"])?;
    require(slug(selected), "invalid book slug")?;
    let site = config(&root.join("site.toml"))?;
    let base = format!(
        "{}/",
        string(&site["site"]["base_url"])?.trim_end_matches('/')
    );
    let mut media = vec![];
    for (directory, label, file) in [
        ("slides", "Slides", "deck.toml"),
        ("films", "Videos", "film.json"),
        ("viz", "Visualizations", "index.html"),
    ] {
        if list(&root.join("books").join(selected).join(directory))?
            .iter()
            .any(|p| p.is_dir() && p.join(file).is_file())
        {
            media.push(format!("[{label}]({base}{selected}/{directory}/) ([sources](books/{selected}/{directory}/))"));
        }
    }
    let proof_entry = format!(
        "[Proof contributions · 证明贡献]({}) · [Mathesis task pool · 总任务榜]({})",
        proof::GUIDE,
        proof::BOARD,
    );
    let mut guide = vec!["".to_owned(), "## Reading and materials".into(), "".into(), format!("[Paper site]({base}) · [Frozen PDF](paper.pdf) · [Citation](CITATION.cff)"), "".into(), format!("[中文阅读]({base}{selected}/zh/) · [Read in English]({base}{selected}/en/)"), "".into(), proof_entry, "".into(), if media.is_empty() { "Media sources have not been prepared yet.".into() } else { media.join(" · ") }, "".into(), format!("These are publication routes; available built materials are inventoried in [mathesis-materials.json]({base}mathesis-materials.json)."), "".into(), "## Book and formalization".into(), "".into(), "Catalog formalization status above is separate from the statement comparisons below. A nearby declaration does not verify the complete written result.".into(), "".into(), "| Book result | Comparison with formal base | Compared declaration |".into(), "|---|---|---|".into()];
    let results = object(&mapping["results"])?;
    for (id, row) in results {
        let gid = row["compared_public_gid"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|g| format!("`{g}`"))
            .unwrap_or_else(|| "—".into());
        guide.push(format!(
            "| `{id}` | {} | {gid} |",
            row["comparison_verdict"].as_str().unwrap_or("pending")
        ));
    }
    if results.is_empty() {
        guide.push("| Pending conversion | Not yet compared | — |".into());
    }
    let review = if root.join(".mathesis/review.json").exists() {
        ".mathesis/review.json"
    } else {
        ".mathesis/REVIEW.md"
    };
    guide.extend(["".into(), format!("Book stage: **{}**; {} pending claims. {}", string(&mapping["stage"])?, array(&mapping["pending_claims"])?.len(), if results.is_empty() { "Comparisons begin with content preparation.".into() } else { format!("[Statement comparisons]({review}).") }), "".into(), "## Repository map".into(), "".into(), "| Zone | Location |".into(), "|---|---|".into(), "| Paper record | `paper.json`, `CITATION.cff`, `paper.pdf`, `manuscript/`, `formalization/nodes.json`, `LICENSES/`, `.mathesis/` |".into(), format!("| Content | `books/{selected}/`: Chinese/English text, figures, visualizations, videos, slides, assets |"), "| Machinery | Upstream and layer managed paths; update with `tbook template update` |".into(), "| Repository front | This README, changelog, contribution guide, licence, project/site/pin configuration, `template.d/` |".into(), "".into(), "See [the enforced layout](docs/layer-mathesis/LAYOUT.md). Preparation run records and built outputs stay outside the committed tree.".into(), "".into()]);
    // Ensure identity is read even when no result is mapped.
    string(&paper["work"]["work"])?;
    let mut bytes = catalog_bytes(root, "README.md")?;
    bytes.extend_from_slice(FRONT_MARKER);
    bytes.extend_from_slice(guide.join("\n").as_bytes());
    Ok(bytes)
}
pub fn front(root: &Path) -> Result<()> {
    if !root.join("paper.json").exists() {
        return Ok(());
    }
    let manifest = json(&root.join(".mathesis/generated.json"))?;
    require(
        hash(&catalog_bytes(root, "README.md")?) == string(&manifest["sha256"]["README.md"])?,
        "README.md: catalog prefix hash mismatch; publisher repair required",
    )?;
    write(&safe(root, "README.md")?, front_bytes(root)?)?;
    println!("Generated README.md repository front");
    Ok(())
}
fn render(path: &Path, values: &Value) -> Result<String> {
    let mut text = fs::read_to_string(path)?;
    for (k, v) in object(values)? {
        text = text.replace(&format!("{{{{{k}}}}}"), &serde_json::to_string(v)?);
    }
    require(
        !text.contains("{{"),
        format!("unfilled parameter in {}", path.display()),
    )?;
    Ok(text)
}
pub struct Fill<'a> {
    pub source: &'a Path,
    pub slug: &'a str,
    pub title_zh: &'a str,
    pub title_en: &'a str,
    pub repository: &'a str,
    pub short_slug_reason: Option<&'a str>,
}
/// Fill owns the book skeleton and imports the exact paths in the publisher's
/// inventory. Retain the host's existing records and publication test edges.
fn filled_registry<'a>(
    root: &Path,
    frozen: &[String],
    book_paths: impl Iterator<Item = &'a String>,
) -> Result<Option<(PathBuf, Value)>> {
    let config = safe(root, ".chrono-harness/config.json")?;
    if !present(&config) {
        return Ok(None);
    }
    let config = json(&config)?;
    let path = safe(root, string(&config["registries"]["filemap"])?)?;
    let mut registry = json(&path)?;
    require(
        registry["schema_version"] == 2,
        "unsupported publication FILEMAP",
    )?;
    let rows = registry["files"]
        .as_array_mut()
        .ok_or_else(|| invalid("FILEMAP requires file rows"))?;
    let mut existing = BTreeSet::new();
    for row in rows.iter() {
        require(
            existing.insert(string(&row["path"])?.to_owned()),
            "duplicate FILEMAP path",
        )?;
    }
    let publication = rows
        .iter()
        .find(|row| row["path"] == "site.toml")
        .ok_or_else(|| invalid("FILEMAP omits the publication site.toml"))?;
    let owner = string(&publication["owner"])?.to_owned();
    let checks: Vec<_> = array(&publication["edges"])?
        .iter()
        .filter(|edge| edge["kind"] == "test-execution")
        .cloned()
        .collect();
    require(
        !checks.is_empty(),
        "site.toml has no registered publication check",
    )?;
    let adapter = "docs/layer-mathesis/native/src/paper.rs";
    require(
        existing.contains(adapter),
        "FILEMAP omits the Mathesis paper adapter",
    )?;
    let metadata = [".mathesis/generated.json", ".mathesis/book.json"];
    let imports = frozen
        .iter()
        .map(String::as_str)
        .chain(metadata)
        .map(|name| (name, true));
    for (name, imported) in imports.chain(book_paths.map(|path| (path.as_str(), false))) {
        if !existing.insert(name.to_owned()) {
            continue;
        }
        let mut edges = checks.clone();
        if imported {
            edges.push(value!({"kind":"runtime-input","to":format!("file:{adapter}")}));
        }
        let mut row = value!({
            "path": name,
            "owner": owner,
            "surface": if name.ends_with(".md") { "documentation" } else { "product" },
            "cost": "unmeasured",
            "edges": edges
        });
        // The publisher can freeze arbitrary research programs alongside the
        // paper. An inventory hash alone supplies no verification contract.
        if !imported || REQUIRED.contains(&name) || metadata.contains(&name) {
            row["verification"] = value!({ "role": "data", "roots": [] });
        }
        rows.push(row);
    }
    rows.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    Ok(Some((path, registry)))
}
pub fn fill(layer: &Layer, root: &Path, args: Fill<'_>) -> Result<()> {
    let p = projection(layer, args.source)?;
    let work = &p.paper["work"];
    require(slug(args.slug), "invalid paper slug")?;
    require(
        work["work"] == args.slug || args.short_slug_reason.is_some_and(|s| !s.trim().is_empty()),
        "zone 2 slug must equal the work id or provide --short-slug-reason",
    )?;
    require(
        args.repository == format!("mathesis-papers/{}", string(&work["repository_name"])?),
        "repository differs from catalog mapping",
    )?;
    require(
        !args.title_zh.is_empty() && work["title"] == args.title_en,
        "provide the Chinese title and the recorded English title",
    )?;
    let book_dir = safe(root, &format!("books/{}", args.slug))?;
    require(
        !present(&root.join("paper.json")) && !present(&book_dir),
        "paper is already populated; import a new publisher projection in a reviewed update",
    )?;
    require(
        layout::issues(layer, root)?.is_empty(),
        "fill requires a clean template layout; run mathesis tidy --dry-run first",
    )?;
    let names = strings(&p.manifest["generated_paths"])?;
    for name in &names {
        let dest = safe(root, name)?;
        require(
            !present(&dest)
                || [
                    "README.md",
                    "CONTRIBUTING.md",
                    "CHANGELOG.md",
                    "LICENSES/CC-BY-4.0.txt",
                ]
                .contains(&name.as_str()),
            format!("publisher import would overwrite {name}"),
        )?;
    }
    safe(root, ".mathesis/generated.json")?;
    safe(root, ".mathesis/book.json")?;
    safe(root, "site.toml")?;
    safe(root, "PROJECT.md")?;
    let date = work["published_on"]
        .as_str()
        .unwrap_or("")
        .split('T')
        .next()
        .unwrap_or("");
    require(
        matches(r"^\d{4}-\d{2}-\d{2}$", date),
        "catalog publication date is missing",
    )?;
    let authors: Vec<_> = array(&work["authors"])?
        .iter()
        .map(|a| a["name"].clone())
        .collect();
    let rules = layer.rules()?;
    let references: Vec<_> = strings(&rules["reference_books"])?
        .into_iter()
        .filter(|slug| root.join("books").join(slug).is_dir())
        .collect();
    let values = value!({"SITE_BASE":format!("https://papers.trureturing.org/{}/", string(&work["repository_name"])?), "SITE_POST_BUILD":layer.hook()?, "REPOSITORY":args.repository, "SLUG":args.slug, "HIDE_BOOKS":references, "TITLE_ZH":args.title_zh,"TITLE_EN":args.title_en,"VERSION":work["current_version"].to_string(),"VERSION_NUMBER":work["current_version"],"AUTHORS":authors,"LICENSE":work["license"],"DATE":date,"WORK":work["work"],"SOURCE_TITLE":work["title"]});
    let skeleton = layer.assets.join("skeleton");
    let site = render(&skeleton.join("site.toml.in"), &values)?;
    let book = render(&skeleton.join("book.toml.in"), &values)?;
    toml::from_str::<toml::Value>(&site)?;
    toml::from_str::<toml::Value>(&book)?;
    let prefix = format!("books/{}/", args.slug);
    let mut book_files = BTreeMap::from([(format!("{prefix}book.toml"), book)]);
    let heading = fs::read_to_string(skeleton.join("README.md.in"))?;
    for (lang, title) in [("zh", args.title_zh), ("en", args.title_en)] {
        book_files.insert(
            format!("{prefix}{lang}/README.md"),
            heading.replace("{{TITLE}}", title),
        );
        book_files.insert(
            format!("{prefix}{lang}/SUMMARY.md"),
            format!("# Summary\n\n[{title}](README.md)\n"),
        );
    }
    for name in strings(&rules["empty_media"])? {
        book_files.insert(format!("{prefix}{name}/.gitkeep"), String::new());
    }
    let viz = format!("{prefix}viz/visualizations.json");
    let registry = filled_registry(root, &names, book_files.keys().chain(std::iter::once(&viz)))?;
    for name in names
        .iter()
        .map(String::as_str)
        .chain([".mathesis/generated.json"])
    {
        let dest = safe(root, name)?;
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::copy(safe(args.source, name)?, dest)?;
    }
    write(&root.join("site.toml"), site)?;
    for (path, content) in book_files {
        write(&safe(root, &path)?, content)?;
    }
    write_json(
        &safe(root, &viz)?,
        &value!({"version":1,"visualizations":[]}),
    )?;
    let mut mapping = value!({"book":args.slug,"work":work["work"],"version":work["current_version"],"titles":{"zh":args.title_zh,"en":args.title_en},"stage":"skeleton","results":{},"pending_claims":p.nodes.iter().map(|n| n["identity"].clone()).collect::<Vec<_>>()});
    if let Some(reason) = args.short_slug_reason {
        mapping["short_slug_reason"] = value!(reason);
    }
    write_json(&root.join(".mathesis/book.json"), &mapping)?;
    let project = root.join("PROJECT.md");
    let text = fs::read_to_string(&project).unwrap_or_default();
    if !text.contains("@docs/layer-mathesis/PROJECT.md") {
        write(
            &project,
            format!("{}\n\n@docs/layer-mathesis/PROJECT.md\n", text.trim_end()),
        )?;
    }
    if let Some((path, registry)) = registry {
        write(
            &path,
            [serde_json::to_vec_pretty(&registry)?, vec![b'\n']].concat(),
        )?;
    }
    front(root)?;
    layout::check(layer, root)?;
    println!("Imported {} version {}: {} frozen files; created zh/en skeleton, {} claims pending conversion", string(&work["work"])?, work["current_version"], names.len(), p.nodes.len());
    Ok(())
}
pub fn check(layer: &Layer, root: &Path, complete: bool) -> Result<Option<Projection>> {
    layout::check(layer, root)?;
    if !root.join("paper.json").exists() {
        require(
            !complete,
            "unfilled template cannot prepare a paper release",
        )?;
        println!("Mathesis template: no selected paper");
        return Ok(None);
    }
    let p = projection(layer, root)?;
    let work = &p.paper["work"];
    let mapping = json(&root.join(".mathesis/book.json"))?;
    require(
        mapping["work"] == work["work"] && mapping["version"] == work["current_version"],
        "book mapping version differs",
    )?;
    require(
        ["skeleton", "complete"].contains(&string(&mapping["stage"])?),
        "unknown book conversion stage",
    )?;
    let selected = string(&mapping["book"])?;
    require(slug(selected), "invalid book slug")?;
    let cfg = config(&root.join("books").join(selected).join("book.toml"))?;
    let meta = &cfg["book"];
    let authors: Vec<_> = array(&work["authors"])?
        .iter()
        .map(|a| a["name"].clone())
        .collect();
    require(
        meta["version"] == work["current_version"].to_string()
            && meta["authors"] == value!(authors)
            && meta["license"] == work["license"],
        "book version/authors/license differs",
    )?;
    require(
        meta["title"] == mapping["titles"] && meta["title"]["en"] == work["title"],
        "book titles differ",
    )?;
    require(
        cfg["mathesis"]
            == value!({"work":work["work"], "version":work["current_version"], "source_title":work["title"]}),
        "book source identity differs",
    )?;
    require(
        meta["editions"] == value!(["zh", "en"]),
        "book editions must be zh, en in order",
    )?;
    let site = config(&root.join("site.toml"))?;
    require(
        site["books"]["order"] == value!([selected])
            && site["site"]["title"] == mapping["titles"]
            && site["site"]["languages"] == value!(["zh", "en"]),
        "site identity/selection differs",
    )?;
    history::repository(root, work, string(&site["site"]["repo"])?)?;
    history::routing(root, work, string(&site["site"]["base_url"])?)?;
    let ids: BTreeSet<_> = p
        .nodes
        .iter()
        .map(|n| string(&n["identity"]).map(str::to_owned))
        .collect::<Result<_>>()?;
    let results = object(&mapping["results"])?;
    let mapped: BTreeSet<_> = results
        .values()
        .map(|v| string(&v["claim"]).map(str::to_owned))
        .collect::<Result<_>>()?;
    let pending = strings(&mapping["pending_claims"])?;
    let pending_set: BTreeSet<_> = pending.iter().cloned().collect();
    require(
        pending.len() == pending_set.len()
            && mapped.is_disjoint(&pending_set)
            && mapped.union(&pending_set).cloned().collect::<BTreeSet<_>>() == ids,
        "claim coverage differs: every node must be mapped or explicitly pending",
    )?;
    requests::result_requests(&mapping)?;
    require(
        site["site"]["post_build"] == layer.hook()?,
        "site.post_build must run the Mathesis site postprocessor; apply the layer migration",
    )?;
    book::check(root, selected, &mapping, complete)?;
    if complete || mapping["stage"] == "complete" {
        require(
            mapping["stage"] == "complete" && pending.is_empty(),
            "book conversion is incomplete; release preparation refused",
        )?;
    }
    println!("Mathesis check: {} version {}; {} generated hashes OK; identity/CFF/book OK; {} mapped results, {} pending claims; stage={}", string(&work["work"])?, work["current_version"], array(&p.manifest["generated_paths"])?.len(), results.len(), pending.len(), string(&mapping["stage"]) ?);
    Ok(Some(p))
}
pub fn zenodo_payload(root: &Path, output: &Path, tag: &str, p: &Projection) -> Result<()> {
    let work = &p.paper["work"];
    require(
        tag == format!("v{}", work["current_version"])
            || tag
                == format!(
                    "{}-v{}",
                    string(&work["repository_name"])?,
                    work["current_version"]
                ),
        "release tag/version differs",
    )?;
    require(!present(output), "Zenodo artifact output already exists")?;
    let creators: Vec<_> = array(&work["authors"])?
        .iter()
        .map(|a| {
            let mut c = value!({"name":a["name"]});
            if a["affiliation"].as_str().is_some_and(|s| !s.is_empty()) {
                c["affiliation"] = a["affiliation"].clone();
            }
            c
        })
        .collect();
    let mut metadata = value!({"metadata":{"title":work["title"],"upload_type":"publication","publication_type":"article","creators":creators,"description":work["abstract_text"].as_str().filter(|s| !s.is_empty()).unwrap_or(string(&work["title"])?),"publication_date":string(&work["published_on"])?.split('T').next().unwrap_or(""),"version":work["current_version"].to_string(),"access_right":"open","license":"cc-by-4.0"}});
    if work["doi"].as_str().is_some_and(|s| !s.is_empty()) {
        metadata["metadata"]["doi"] = work["doi"].clone();
    }
    let mut files = vec![];
    let names = strings(&p.manifest["generated_paths"])?;
    for name in names
        .iter()
        .map(String::as_str)
        .chain([".mathesis/generated.json"])
    {
        let bytes = catalog_bytes(root, name)?;
        let dest = output.join("files").join(name);
        write(&dest, &bytes)?;
        files.push(
            value!({"path":format!("files/{name}"), "sha256":hash(&bytes), "bytes":bytes.len()}),
        );
    }
    write_json(&output.join("metadata.json"), &metadata)?;
    write_json(
        &output.join("files.json"),
        &value!({"files":files,"source_snapshot":p.manifest["snapshot_identity"],"existing_doi":work["doi"],"concept_doi":work["concept_doi"],"tag":tag}),
    )?;
    println!(
        "Prepared Zenodo payload: {} exact files, metadata.json, files.json; no network calls",
        files.len()
    );
    Ok(())
}
pub fn zenodo(layer: &Layer, root: &Path, output: &Path, tag: &str) -> Result<()> {
    let p = check(layer, root, true)?.ok_or_else(|| invalid("no selected paper"))?;
    zenodo_payload(root, output, tag, &p)
}
