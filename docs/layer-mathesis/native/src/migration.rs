use crate::{
    layout::{self, Layer},
    paper,
    util::*,
};
use serde_json::Value;
use std::{fs, path::Path};
use toml_edit::{value, DocumentMut, Item};
fn configure_hook(layer: &Layer, root: &Path, canonical_base: bool) -> Result<Vec<String>> {
    let path = safe(root, "site.toml")?;
    let text = fs::read_to_string(&path)?;
    let cfg = paper::config(&path)?;
    let hook = layer.hook()?;
    let existing = cfg["site"].get("post_build");
    if existing.is_none() && !root.join(".mathesis/book.json").exists() {
        return Ok(vec!["No selected Mathesis paper or inherited hook; publisher fill configures the bootstrap.".into()]);
    }
    let legacy: Value = serde_json::from_str(include_str!("../legacy-site-hooks.json"))?;
    require(
        existing.is_none()
            || existing == Some(&hook)
            || array(&legacy)?.iter().any(|v| Some(v) == existing),
        "site.post_build is customized; integrate the native Mathesis bootstrap manually",
    )?;
    let mut doc = text
        .parse::<DocumentMut>()
        .map_err(|e| invalid(e.to_string()))?;
    require(
        doc.get("site").is_some_and(Item::is_table),
        "site.toml has no [site] section",
    )?;
    let mut command = toml_edit::Array::new();
    for arg in strings(&hook)? {
        command.push(arg)
    }
    doc["site"]["post_build"] = value(command);
    if canonical_base {
        let repo = string(&cfg["site"]["repo"])?;
        let (_, name) = repo
            .split_once('/')
            .ok_or_else(|| invalid("site repository is invalid"))?;
        let old = cfg["site"]["base_url"].as_str().unwrap_or("");
        if old.is_empty() || old.starts_with("https://mathesis-papers.github.io/") {
            doc["site"]["base_url"] = value(format!("https://papers.trureturing.org/{name}/"));
        }
    }
    let updated = doc.to_string();
    let verified: toml::Value = toml::from_str(&updated)?;
    require(
        serde_json::to_value(&verified)?["site"]["post_build"] == hook,
        "Mathesis hook migration did not produce the expected command",
    )?;
    if updated != text {
        write(&path, updated)?;
    }
    Ok(vec!["Configured the native Mathesis bootstrap; absent layers/unrelated builds skip, matching papers remain strict.".into()])
}
pub fn migrate(layer: &Layer, root: &Path, version: &str) -> Result<Vec<String>> {
    match version {
        "0.3.0" => configure_hook(layer, root, true),
        "0.3.1" => configure_hook(layer, root, false),
        "0.5.0" => {
            paper::front(root)?;
            let (moves, protected) = layout::tidy(layer, root, false, None)?;
            Ok(vec![format!("Four-zone layout: {} legacy entries can be archived outside the repository; {} owner repairs reported. Condense statement review into .mathesis/REVIEW.md, then run mathesis tidy --dry-run/--apply, front and check. Paper-record/content bytes preserved.",moves.len(),protected.len())])
        }
        "0.6.0" => {
            if !root.join("paper.json").is_file() || !root.join(".mathesis/book.json").is_file() {
                return Ok(vec![]);
            }
            let mapping = json(&safe(root, ".mathesis/book.json")?)?;
            let selected = string(&mapping["book"])?;
            require(slug(selected), "invalid selected book slug")?;
            let dir = safe(root, &format!("books/{selected}/films"))?;
            fs::create_dir_all(&dir)?;
            if list(&dir)?.is_empty() {
                write(&dir.join(".gitkeep"), "")?;
            }
            paper::front(root)?;
            Ok(vec![
                "Enabled film sources and refreshed the paper repository guide.".into(),
            ])
        }
        "0.8.0" => {
            let mut notes = configure_hook(layer, root, true)?;
            if root.join("paper.json").is_file() {
                paper::front(root)?;
            }
            notes.push("All Mathesis runtime policy is native Rust. Legacy updater hooks are external tbook ABI bridges only; no Python runtime fallback remains.".into());
            Ok(notes)
        }
        "0.8.1" => {
            if root.join("paper.json").is_file() {
                paper::front(root)?;
            }
            Ok(vec![
                "Added proof contribution links to the paper repository guide.".into(),
            ])
        }
        "all" => {
            let mut notes = vec![];
            for v in ["0.3.0", "0.3.1", "0.5.0", "0.6.0", "0.8.0", "0.8.1"] {
                notes.extend(migrate(layer, root, v)?)
            }
            Ok(notes)
        }
        _ => Err(invalid(format!(
            "unsupported Mathesis migration {version}; use an installed migration version or all"
        ))),
    }
}
/// Native ordinary layer-update entrypoint; the external tbook updater owns
/// download, ownership conflict handling, version selection and hook discovery.
pub fn update(_layer: &Layer, root: &Path, args: &[String]) -> Result<()> {
    require(
        !args
            .iter()
            .any(|a| a == "--layer" || a.starts_with("--layer=")),
        "update-layer always selects Mathesis; do not override --layer",
    )?;
    let mut borrowed = vec!["template", "update", "--layer", "mathesis"];
    borrowed.extend(args.iter().map(String::as_str));
    let out = tbook(root, &borrowed)?;
    print!("{}", String::from_utf8_lossy(&out.stdout));
    if !args.iter().any(|a| a == "--dry-run") {
        // The updater may just have installed a different native revision.
        // Validate through that installed launcher, never the old in-memory policy.
        let checked = run(std::process::Command::new("bash")
            .arg(root.join("docs/layer-mathesis/mathesis"))
            .arg("--root")
            .arg(root)
            .args(["check", "--layout-only"])
            .current_dir(root))?;
        print!("{}", String::from_utf8_lossy(&checked.stdout));
    }
    Ok(())
}
