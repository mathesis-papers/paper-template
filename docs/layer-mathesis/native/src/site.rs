#![allow(unexpected_cfgs)]
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(not(verus_keep_ghost))]
use crate::{history, media, paper, proof, requests, util::*};
#[cfg(not(verus_keep_ghost))]
use serde_json::{json as value, Value};
#[cfg(not(verus_keep_ghost))]
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
/// Replace an existing language index if its bytes match the redirect or its published digest.
#[cfg_attr(verus_keep_ghost, verus_spec(allowed => ensures
    allowed == (same_redirect || match published_digest {
        Some(recorded) => recorded@ == actual_digest@,
        None => false,
    })
))]
pub fn can_replace_reading_page(
    same_redirect: bool,
    published_digest: Option<&str>,
    actual_digest: &str,
) -> bool {
    same_redirect
        || match published_digest {
            Some(recorded) => recorded == actual_digest,
            None => false,
        }
}

#[cfg(not(verus_keep_ghost))]
pub fn url(out: &Path, base: &str, path: &str) -> Result<Option<String>> {
    let path_no_slash = path.strip_suffix('/').unwrap_or(path);
    require(relative(path_no_slash), "invalid published material path")?;
    let mut target = safe(out, path_no_slash)?;
    if path.ends_with('/') {
        target = safe(out, &format!("{path}index.html"))?;
    }
    Ok(if target.is_file() && fs::metadata(&target)?.len() > 0 {
        Some(format!("{base}{path}"))
    } else {
        None
    })
}
#[cfg(not(verus_keep_ghost))]
pub fn emit(root: &Path, out: &Path) -> Result<Value> {
    let mapping = json(&safe(root, ".mathesis/book.json")?)?;
    let paper = json(&safe(root, "paper.json")?)?;
    let work = &paper["work"];
    let manifest = json(&safe(out, "manifest.json")?)?;
    let selected = string(&mapping["book"])?;
    require(slug(selected), "invalid Mathesis book slug")?;
    let books = array(&manifest["books"])?;
    require(
        manifest["schema"] == "trureturing-books.site.v1"
            && books.len() == 1
            && books[0]["slug"] == selected,
        "Mathesis requires exactly one published book",
    )?;
    require(
        mapping["work"] == work["work"] && mapping["version"] == work["current_version"],
        "Mathesis mapping and paper identity differ",
    )?;
    let config = paper::config(&safe(root, "site.toml")?)?;
    let repo = string(&config["site"]["repo"])?;
    history::repository(root, work, repo)?;
    require(
        manifest["site"]["repo"] == repo,
        "site repository differs from paper",
    )?;
    let base = string(&config["site"]["base_url"])?.to_owned();
    let routing_repo = history::routing(root, work, &base)?;
    let book = &books[0];
    let mut reading = serde_json::Map::new();
    for edition in array(&book["editions"])? {
        if let Some(path) = edition["html"].as_str().filter(|s| !s.is_empty()) {
            if let Some(u) = url(out, &base, path)? {
                let lang = string(&edition["lang"])?;
                require(slug(lang), "invalid reading language")?;
                reading.insert(lang.into(), value!(u));
            }
        }
    }
    let mut slides: BTreeMap<(String, String), Value> = BTreeMap::new();
    for file in array(&book["files"])? {
        let kind = string(&file["kind"])?;
        if !["slides-pdf", "slides-notes-pdf"].contains(&kind) {
            continue;
        }
        let Some(u) = url(out, &base, string(&file["path"])?)? else {
            continue;
        };
        let id = string(&file["variant"])?;
        let lang = string(&file["lang"])?;
        let row = slides
            .entry((id.into(), lang.into()))
            .or_insert_with(|| value!({"id":id,"language":lang,"pdf_url":null,"notes_url":null}));
        row[if kind == "slides-pdf" {
            "pdf_url"
        } else {
            "notes_url"
        }] = value!(u);
    }
    let mut viz = vec![];
    let mut identities = book["media"]["viz"].as_array().cloned().unwrap_or_default();
    identities.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    for id in identities {
        let id = string(&id)?;
        require(slug(id), "invalid visualization id")?;
        if let Some(u) = url(out, &base, &format!("{selected}/viz/{id}/"))? {
            viz.push(value!({"id":id,"url":u}));
        }
    }
    let mut videos = vec![];
    let registry = safe(out, &format!("{selected}/films/films.json"))?;
    if registry.is_file() {
        let films = json(&registry)?;
        require(
            films["book"] == selected,
            "film registry differs from selected book",
        )?;
        for film in array(&films["films"])? {
            if film["built"] != true
                || !book["media"]["films"]
                    .as_array()
                    .is_some_and(|a| a.contains(&film["id"]))
            {
                continue;
            }
            let id = string(&film["id"])?;
            require(slug(id), "invalid film id")?;
            let outputs = film.get("videos").cloned().unwrap_or_else(|| value!({}));
            let mut keys: Vec<_> = object(&outputs)?.keys().collect();
            keys.sort();
            for variant in keys {
                if variant == "cover" {
                    continue;
                }
                let path = string(&outputs[variant])?;
                require(
                    ["narrated", "narrated_720p", "music_only", "music_only_720p"]
                        .contains(&variant.as_str())
                        && path.ends_with(".mp4"),
                    "invalid film output",
                )?;
                let mp4 = url(out, &base, &format!("{selected}/films/{path}"))?;
                let page = url(out, &base, &format!("{selected}/films/"))?;
                if let (Some(mp4), Some(page)) = (mp4, page) {
                    let poster = if let Some(p) = film["poster"].as_str().filter(|s| !s.is_empty())
                    {
                        url(out, &base, &format!("{selected}/films/{p}"))?
                    } else {
                        None
                    };
                    videos.push(value!({"id":format!("{id}-{variant}"),"title":film["title"].as_str().filter(|s|!s.is_empty()).unwrap_or(id),"url":format!("{page}#{id}"),"mp4_url":mp4,"poster_url":poster}));
                }
            }
        }
    }
    let mut links: BTreeMap<u128, Value> = BTreeMap::new();
    if let Some(groups) = manifest["formalization_requests"].as_array() {
        for request in groups {
            let uses: Vec<_> = array(&request["uses"])?
                .iter()
                .filter(|u| u["book"] == selected)
                .collect();
            if uses.is_empty() {
                continue;
            }
            let address = string(&request["request"])?;
            let n = requests::number(address)?;
            require(!links.contains_key(&n), "duplicate formalization request")?;
            let source_re = regex::Regex::new(r"\s*\((?:thm|lem|cor|prop):[^)]+\)").unwrap();
            let labels: BTreeSet<_> = uses
                .iter()
                .map(|u| string(&u["source"]).map(|s| source_re.replace_all(s, "").into_owned()))
                .collect::<Result<_>>()?;
            links.insert(
                n,
                value!({"url":address,"label":labels.into_iter().collect::<Vec<_>>().join("; ")}),
            );
        }
    }
    for link in requests::result_requests(&mapping)? {
        links
            .entry(requests::number(string(&link["url"])?)?)
            .or_insert(link);
    }
    let materials = value!({"schema":"mathesis.materials.v1","work":work["work"],"version":work["current_version"],"repository_url":format!("https://github.com/{routing_repo}"),"site_url":base,"doi":work["doi"],"reading":reading,"slides":slides.into_values().collect::<Vec<_>>(),"visualizations":viz,"videos":videos,"formalization_requests":links.into_values().collect::<Vec<_>>()});
    // Validate all inputs/collisions before changing public output.
    let adapted = media::adapted(out, selected, work)?;
    let history_files = history::files(root, string(&work["work"])?)?;
    let mut copies = vec![];
    let mut redirects = vec![];
    if root.join(history::HISTORY).is_file() {
        let original = match paper["files"]["source"].get("original_path") {
            Some(path) => {
                let path = string(path)?;
                require(
                    ["source.archive", "manuscript/original-source.archive"].contains(&path),
                    "invalid original collected source path",
                )?;
                Some(path)
            }
            None if paper["files"]["source"]["path"] == "manuscript/" => None,
            None => {
                require(
                    paper["files"]["source"]["path"] == "source.archive",
                    "invalid original collected source path",
                )?;
                Some("source.archive")
            }
        };
        let generated = json(&root.join(".mathesis/generated.json"))?;
        let downloads = std::iter::once(("paper.pdf", "paper.pdf"))
            .chain(original.map(|name| (name, "source.archive")));
        for (name, dest) in downloads {
            let source = safe(root, name)?;
            require(
                source.is_file() && digest(&source)? == string(&generated["sha256"][name])?,
                "original collected paper download is absent",
            )?;
            copies.push((source, safe(out, dest)?));
        }
        for lang in object(&materials["reading"])?.keys() {
            let target = html(&format!("../{selected}/{lang}/"));
            let page = safe(out, &format!("{lang}/index.html"))?;
            let text=format!("<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"refresh\" content=\"0;url={target}\"><a href=\"{target}\">Read the paper</a>\n");
            if page.exists() {
                let bytes = fs::read(&page)?;
                let catalogue = manifest["localized_catalogue_sha256"][lang].as_str();
                require(
                    can_replace_reading_page(bytes == text.as_bytes(), catalogue, &hash(&bytes)),
                    "built content conflicts with an old reading address",
                )?;
            }
            redirects.push((page, text));
        }
    }
    let landing = safe(out, &format!("{selected}/index.html"))?;
    require(landing.is_file(), "book landing page is missing")?;
    let proof_panel = proof::landing(root, &routing_repo, &landing)?;
    let index = safe(out, "index.html")?;
    let manifest_out = safe(out, "mathesis-materials.json")?;
    // Historical downloads must not collide with a current output destination.
    for name in object(&history_files)?.keys() {
        require(
            name != "index.html" && name != "mathesis-materials.json",
            "historical output collision",
        )?;
    }
    history::emit(root, out, string(&work["work"])?)?;
    for (source, dest) in copies {
        fs::copy(source, dest)?;
    }
    for (page, text) in redirects {
        write(&page, text)?;
    }
    if let Some((page, text)) = adapted {
        write(&page, text)?;
    }
    if let Some(page) = proof_panel {
        write(&landing, page)?;
    }
    let target = html(&format!("{selected}/"));
    write(&index,format!("<!doctype html>\n<html lang=\"en\"><meta charset=\"utf-8\"><meta http-equiv=\"refresh\" content=\"0;url={target}\"><link rel=\"canonical\" href=\"{}\"><title>Mathesis paper</title><p><a href=\"{target}\">Open the paper</a></p></html>\n",html(&format!("{base}{selected}/"))))?;
    write_json(&manifest_out, &materials)?;
    println!(
        "Mathesis site: root → {selected}/; {} readings, {} slide editions, {} visualizations",
        object(&materials["reading"])?.len(),
        array(&materials["slides"])?.len(),
        array(&materials["visualizations"])?.len()
    );
    Ok(materials)
}
#[cfg(not(verus_keep_ghost))]
pub fn post_build(root: &Path, out: &Path) -> Result<Option<Value>> {
    if !root.join("docs/layer-mathesis/mathesis").is_file() {
        println!(
            "Mathesis post-build skipped: layer launcher is absent from repository being built"
        );
        return Ok(None);
    }
    if !present(&root.join(".mathesis/book.json")) {
        println!("Mathesis post-build skipped: no .mathesis/book.json in repository being built");
        return Ok(None);
    }
    let mapping = json(&safe(root, ".mathesis/book.json")?)?;
    let manifest = json(&safe(out, "manifest.json")?)?;
    let selected = string(&mapping["book"])?;
    if !array(&manifest["books"])?
        .iter()
        .any(|b| b["slug"] == selected)
    {
        println!(
            "Mathesis post-build skipped: mapped book {selected:?} is absent from site manifest"
        );
        return Ok(None);
    }
    emit(root, out).map(Some)
}
