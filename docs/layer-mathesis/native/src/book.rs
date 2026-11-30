//! Layer-only mapping checks. tbook checks its own grammar, parity and evidence;
//! Pandoc supplies a public AST for the additional Mathesis claim attributes.
use crate::{paper, util::*};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
const FORMAL: [&str; 4] = ["theorem", "lemma", "proposition", "corollary"];
const OPEN: [&str; 2] = ["conjecture", "problem"];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Env {
    pub id: String,
    pub kind: String,
    pub attrs: BTreeMap<String, String>,
    pub lean: Vec<String>,
}
fn visit<'a>(v: &'a Value, kind: &str, result: &mut Vec<&'a Value>) {
    match v {
        Value::Object(m) => {
            if m.get("t").and_then(Value::as_str) == Some(kind) {
                result.push(v);
            }
            for child in m.values() {
                visit(child, kind, result);
            }
        }
        Value::Array(a) => {
            for child in a {
                visit(child, kind, result);
            }
        }
        _ => (),
    }
}
fn pandoc_path() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("PANDOC") {
        return Ok(p.into());
    }
    let paths: Vec<_> =
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    for p in &paths {
        let executable = p.join("pandoc");
        if executable.is_file() {
            return Ok(executable);
        }
    }
    // pypandoc_binary is an external tbook dependency. Find its shipped executable
    // without importing the upstream Python model or executing a Python adapter.
    let mut prefixes: Vec<_> = paths
        .iter()
        .filter_map(|p| p.parent().map(Path::to_owned))
        .collect();
    if let Some(p) = std::env::var_os("TBOOK_TOOLCHAIN") {
        prefixes.push(PathBuf::from(p).join("venv"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        prefixes.push(cwd.join(".venv"));
    }
    for prefix in prefixes {
        let pattern = prefix.join("lib/python*/site-packages/pypandoc/files/pandoc");
        if let Ok(found) = glob::glob(&pattern.to_string_lossy()) {
            if let Some(p) = found
                .filter_map(std::result::Result::ok)
                .find(|p| p.is_file())
            {
                return Ok(p);
            }
        }
    }
    Err(invalid("Pandoc executable not found: install the existing tbook requirements and set PANDOC to pypandoc's executable, or put pandoc on PATH"))
}
// tbook's public book grammar lets a top-level Div fence interrupt prose or
// display math (tools/tbook/mdscan.py: DIV_OPEN_RE / parse_blocks). Pandoc's
// Markdown reader needs blank separation there. Adapt only that boundary in
// memory; tbook check remains the authority for grammar and evidence policy.
fn pandoc_input(text: &str) -> Result<String> {
    let open = regex::Regex::new(
        r#"^:{3,}\s*(?:\{(?:[^{}"']|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')*\}|[A-Za-z][\w-]*)\s*:*\s*$"#,
    ).unwrap();
    let open_like = regex::Regex::new(r"^:{3,}\s*\{").unwrap();
    let close = regex::Regex::new(r"^:{3,}\s*$").unwrap();
    let fence = regex::Regex::new(r"^ {0,3}(`{3,}|~{3,})(.*)$").unwrap();
    let blank = regex::Regex::new(r"\n[ \t\r]*\n").unwrap();
    let mut output = String::with_capacity(text.len());
    let mut code: Option<(u8, usize)> = None;
    let mut literal_end = 0;
    let mut depth = 0;
    let mut offset = 0;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        let body = line.trim_end_matches(['\r', '\n']);
        if let Some((ch, count)) = code {
            let tail = body.trim_start_matches(' ');
            if body.len() - tail.len() <= 3
                && tail.bytes().take_while(|b| *b == ch).count() >= count
                && tail.trim_start_matches(ch as char).trim().is_empty()
            {
                code = None;
            }
            output.push_str(line);
            offset += line.len();
            continue;
        }
        if offset >= literal_end {
            if let Some(m) = fence.captures(body) {
                let run = m.get(1).unwrap().as_str();
                // Backticks in the info string make this inline code, not a fence.
                if run.starts_with('~') || !m[2].contains('`') {
                    code = Some((run.as_bytes()[0], run.len()));
                    output.push_str(line);
                    offset += line.len();
                    continue;
                }
            }
            let opening = open.is_match(body);
            require(
                opening || !open_like.is_match(body),
                format!("line {}: cannot parse fenced div opening", index + 1),
            )?;
            if opening || (depth > 0 && close.is_match(body)) {
                if opening {
                    depth += 1;
                } else {
                    depth -= 1;
                }
                output.push('\n');
                output.push_str(line);
                if !line.ends_with('\n') {
                    output.push('\n');
                }
                output.push('\n');
                offset += line.len();
                continue;
            }
        }
        // Keep comments and code spans opaque, including spans across lines.
        // A blank line ends an inline-code paragraph. Indented code cannot
        // contain a top-level Div boundary, and must not open an inline span.
        if !body.starts_with("    ") && !body.starts_with('\t') {
            let mut pos = literal_end.saturating_sub(offset).min(line.len());
            while pos < line.len() {
                let rest = &line[pos..];
                if rest.starts_with("<!--") {
                    literal_end = text[offset + pos + 4..]
                        .find("-->")
                        .map_or(text.len(), |n| offset + pos + 4 + n + 3);
                    pos = (literal_end - offset).min(line.len());
                } else if rest.starts_with('`') {
                    let count = rest.bytes().take_while(|b| *b == b'`').count();
                    let start = offset + pos + count;
                    let end = blank
                        .find(&text[start..])
                        .map_or(text.len(), |m| start + m.start());
                    let mut seek = start;
                    while let Some(n) = text[seek..end].find('`') {
                        let at = seek + n;
                        let run = text[at..end].bytes().take_while(|b| *b == b'`').count();
                        seek = at + run;
                        if run == count {
                            literal_end = seek;
                            break;
                        }
                    }
                    pos = literal_end
                        .saturating_sub(offset)
                        .max(pos + count)
                        .min(line.len());
                } else {
                    pos += rest.chars().next().unwrap().len_utf8();
                    if rest.starts_with('\\') && pos < line.len() {
                        pos += line[pos..].chars().next().unwrap().len_utf8();
                    }
                }
            }
        }
        output.push_str(line);
        offset += line.len();
    }
    require(depth == 0, "fenced div is never closed")?;
    Ok(output)
}
pub fn parse_markdown(text: &str) -> Result<Value> {
    let bytes = pandoc_input(text)?.into_bytes();
    let program = pandoc_path()?;
    let mut child = Command::new(&program)
        .args(["--from=markdown+fenced_divs", "--to=json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut input = child
        .stdin
        .take()
        .ok_or_else(|| invalid("Pandoc stdin unavailable"))?;
    // Write concurrently to avoid a full pipe blocking a large AST read.
    let writer = std::thread::spawn(move || input.write_all(&bytes));
    let out = child.wait_with_output()?;
    writer
        .join()
        .map_err(|_| invalid("Pandoc input writer failed"))??;
    require(
        out.status.success(),
        format!(
            "Pandoc AST failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ),
    )?;
    Ok(serde_json::from_slice(&out.stdout)?)
}
pub fn environments(ast: &Value) -> Result<Vec<Env>> {
    let mut divs = vec![];
    visit(ast, "Div", &mut divs);
    let mut result = vec![];
    for div in divs {
        let attr = &div["c"][0];
        let classes = strings(&attr[1])?;
        let kind = classes.iter().find(|c| {
            FORMAL.contains(&c.as_str())
                || OPEN.contains(&c.as_str())
                || [
                    "definition",
                    "example",
                    "remark",
                    "proof",
                    "viz",
                    "film",
                    "slides",
                    "figure",
                ]
                .contains(&c.as_str())
        });
        let Some(kind) = kind else { continue };
        let mut attrs = BTreeMap::new();
        for kv in array(&attr[2])? {
            let pair = array(kv)?;
            require(pair.len() == 2, "malformed Pandoc attribute")?;
            attrs.insert(string(&pair[0])?.to_owned(), string(&pair[1])?.to_owned());
        }
        let lean = attrs
            .get("lean")
            .map(|s| {
                regex::Regex::new(r"[\s,]+")
                    .unwrap()
                    .split(s.trim())
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        result.push(Env {
            id: string(&attr[0])?.to_owned(),
            kind: kind.clone(),
            attrs,
            lean,
        });
    }
    Ok(result)
}
pub fn chapter_paths(summary: &Value) -> Result<Vec<String>> {
    let mut links = vec![];
    visit(summary, "Link", &mut links);
    let mut paths = vec![];
    for link in links {
        let path = string(&link["c"][2][0])?;
        if path.is_empty() {
            continue;
        }
        require(
            relative(path) && path.ends_with(".md"),
            format!("chapter path must stay inside edition: {path}"),
        )?;
        paths.push(path.to_owned());
    }
    let unique: BTreeSet<_> = paths.iter().collect();
    require(unique.len() == paths.len(), "duplicate chapter in SUMMARY")?;
    Ok(paths)
}
fn letter(c: char) -> bool {
    let o = c as u32;
    c.is_ascii_alphabetic()
        || c == '_'
        || ((0x3b1..=0x3c9).contains(&o) && o != 0x3bb)
        || ((0x391..=0x3a9).contains(&o) && o != 0x3a0 && o != 0x3a3)
        || (0x3ca..=0x3fb).contains(&o)
        || (0x1f00..=0x1ffe).contains(&o)
        || (0x2100..=0x214f).contains(&o)
        || (0x1d49c..=0x1d59f).contains(&o)
}
pub fn valid_gid(gid: &str) -> bool {
    let re = regex::Regex::new(
        r"^(D[0-9]+/S[0-9]+/(?:[A-Za-z_][A-Za-z0-9_]*/)*[A-Za-z_][A-Za-z0-9_]*)\.(.+)$",
    )
    .unwrap();
    let Some(m) = re.captures(gid) else {
        return false;
    };
    let mut rest = m.get(2).unwrap().as_str();
    if rest.chars().any(|c| c.is_whitespace() || c == ',') {
        return false;
    }
    loop {
        if let Some(s) = rest.strip_prefix('«') {
            let Some((c, r)) = s.split_once('»') else {
                return false;
            };
            if c.is_empty() || c.contains('«') {
                return false;
            };
            rest = r;
        } else {
            let (part, r) = rest.split_once('.').unwrap_or((rest, ""));
            let mut chars = part.chars();
            if !chars.next().is_some_and(letter)
                || !chars.all(|c| {
                    letter(c)
                        || c.is_ascii_digit()
                        || "'!?".contains(c)
                        || (0x2080..=0x2089).contains(&(c as u32))
                        || (0x2090..=0x209c).contains(&(c as u32))
                        || (0x1d62..=0x1d6a).contains(&(c as u32))
                })
            {
                return false;
            };
            rest = if r.is_empty() {
                if rest.ends_with('.') {
                    return false;
                } else {
                    ""
                }
            } else {
                &rest[part.len()..]
            };
        }
        if rest.is_empty() {
            return true;
        }
        let Some(r) = rest.strip_prefix('.') else {
            return false;
        };
        if r.is_empty() {
            return false;
        };
        rest = r;
    }
}
pub fn mapping_envs(mapping: &Value, envs: &[Env], lang: &str) -> Result<()> {
    let results = object(&mapping["results"])?;
    let selected: Vec<_> = envs
        .iter()
        .filter(|e| {
            FORMAL.contains(&e.kind.as_str())
                || OPEN.contains(&e.kind.as_str())
                || e.attrs.get("mathesis").is_some_and(|s| !s.is_empty())
        })
        .collect();
    let ids: BTreeSet<_> = selected.iter().map(|e| &e.id).collect();
    require(
        selected.len() == ids.len() && ids == results.keys().collect(),
        format!("{lang} result ids differ from claim mapping"),
    )?;
    for env in selected {
        let id = &env.id;
        let row = &results[id];
        let prefix = format!("{lang} #{id}");
        if let (Some(link), Some(request)) =
            (row.get("formalization_request"), env.attrs.get("request"))
        {
            require(
                link["url"] == *request,
                format!("{prefix}: book mapping and written-proof request differ"),
            )?;
        }
        require(
            env.attrs.get("mathesis").map(String::as_str) == Some(string(&row["claim"])?)
                && env.lean == strings(&row["gids"])?,
            format!("{prefix}: claim/GIDs differ from book mapping"),
        )?;
        require(
            env.lean.len() == env.lean.iter().collect::<BTreeSet<_>>().len(),
            format!("{prefix}: duplicate GID"),
        )?;
        let verdict = string(&row["comparison_verdict"])?;
        require(
            ["same", "special case", "variant", "none"].contains(&verdict),
            format!("{prefix}: comparison_verdict must be same / special case / variant / none"),
        )?;
        require(
            row.get("compared_public_gid").is_some() && row.get("comparison_commit").is_some(),
            format!("{prefix}: record compared_public_gid (or null) and comparison_commit"),
        )?;
        require(
            row["comparison_commit"]
                .as_str()
                .is_some_and(|s| matches(r"^[a-f0-9]{40}$", s)),
            format!("{prefix}: comparison_commit must be the inspected full commit"),
        )?;
        let closest = &row["compared_public_gid"];
        if verdict == "none" {
            require(
                closest.is_null(),
                format!("{prefix}: none requires compared_public_gid=null"),
            )?;
        } else {
            require(
                closest.as_str().is_some_and(|s| !s.is_empty()),
                format!("{prefix}: comparison needs the inspected closest public declaration"),
            )?;
            require(
                valid_gid(string(closest)?),
                format!("{prefix}: invalid compared_public_gid"),
            )?;
        }
        if verdict == "same" {
            require(
                FORMAL.contains(&env.kind.as_str())
                    && env.attrs.get("status").map(String::as_str) != Some("written-proof")
                    && env.lean.contains(&string(closest)?.to_owned()),
                format!("{prefix}: same requires a formal result citing that exact declaration"),
            )?;
        } else {
            require(
                env.lean.is_empty(),
                format!(
                    "{prefix}: a special case / variant / none must not cite Lean as verification"
                ),
            )?;
            if FORMAL.contains(&env.kind.as_str()) {
                require(
                    env.attrs.get("status").map(String::as_str) == Some("written-proof"),
                    format!("{prefix}: manuscript-proved unmatched results require written-proof"),
                )?;
            }
        }
    }
    Ok(())
}
pub fn check(root: &Path, selected: &str, mapping: &Value, complete: bool) -> Result<()> {
    let upstream = paper::config(&root.join("template.toml"))?;
    let version = string(&upstream["template"]["version"])?;
    let v: Vec<_> = version
        .split('.')
        .map(str::parse::<u64>)
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| invalid("upstream version must be a stable semantic version"))?;
    require(v.len()==3 && v.as_slice() >= [0,8,2].as_slice(),"Mathesis requires upstream written-proof and site.post_build support from version 0.8.2 or later")?;
    let checked = tbook(root, &["check", "--offline"])?;
    print!("{}", String::from_utf8_lossy(&checked.stdout));
    let listed = tbook(root, &["books"])?;
    let names: String = String::from_utf8_lossy(&listed.stdout).into_owned();
    // `books` is human output in older releases; use hide/order config plus the
    // check above, rather than treating it as an invented JSON model interface.
    require(
        names.lines().collect::<Vec<_>>() == vec![selected],
        "one visible book is required",
    )?;
    let request_output = tbook(root, &["requests", "--json"])?;
    let groups: Value = serde_json::from_slice(&request_output.stdout)?;
    let mut expected_written = BTreeSet::new();
    for group in array(&groups)? {
        for usage in array(&group["uses"])? {
            if usage["book"] == selected {
                expected_written.insert((
                    string(&usage["id"])?.to_owned(),
                    string(&group["request"])?.to_owned(),
                    string(&usage["proof"])?.to_owned(),
                    string(&usage["doi"])?.to_owned(),
                    string(&usage["source"])?.to_owned(),
                ));
            }
        }
    }
    let mut found_written = BTreeSet::new();
    let mut edition_shapes = vec![];
    for lang in ["zh", "en"] {
        let edition = root.join("books").join(selected).join(lang);
        let summary =
            fs::read_to_string(safe(root, &format!("books/{selected}/{lang}/SUMMARY.md"))?)?;
        let paths = chapter_paths(&parse_markdown(&summary)?)?;
        let mut envs = vec![];
        for path in &paths {
            let text = fs::read_to_string(safe(&edition, path)?)?;
            if complete || mapping["stage"] == "complete" {
                require(
                    !text.contains("Publisher-created skeleton"),
                    "book still has a skeleton",
                )?;
            }
            let parsed = environments(&parse_markdown(&text)?)?;
            for e in &parsed {
                if e.attrs.get("status").map(String::as_str) == Some("written-proof") {
                    found_written.insert((
                        e.id.clone(),
                        e.attrs.get("request").cloned().unwrap_or_default(),
                        e.attrs.get("proof").cloned().unwrap_or_default(),
                        e.attrs.get("doi").cloned().unwrap_or_default(),
                        e.attrs.get("source").cloned().unwrap_or_default(),
                    ));
                }
            }
            envs.extend(parsed);
        }
        mapping_envs(mapping, &envs, lang)?;
        // The upstream checker owns complete parity. This independently checks
        // the Mathesis-bearing environment sequence as seen by Pandoc.
        edition_shapes.push((
            paths,
            envs.iter()
                .map(|e| {
                    (
                        e.id.clone(),
                        e.kind.clone(),
                        e.lean.clone(),
                        e.attrs.get("mathesis").cloned(),
                    )
                })
                .collect::<Vec<_>>(),
        ));
    }
    require(
        edition_shapes[0] == edition_shapes[1],
        "book edition parity: Pandoc mapping environment/chapter sequence differs",
    )?;
    require(
        found_written == expected_written,
        "Pandoc/tbook written-proof interpretation differs; refuse ambiguous grammar",
    )?;
    Ok(())
}
