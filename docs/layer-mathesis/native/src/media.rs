use crate::util::*;
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path};
#[derive(Clone)]
struct Node {
    tag: String,
    attrs: BTreeMap<String, String>,
    start: usize,
    content: usize,
    stop: usize,
    end: usize,
}
// A span scanner for generated tbook HTML. Raw script/style, comments and
// quoted '>' are skipped. All untouched slices (player/source URLs included)
// are emitted verbatim; this does not serialize a second DOM or renderer.
fn elements(text: &str) -> Result<Vec<Node>> {
    let mut nodes = vec![];
    let mut stack: Vec<Node> = vec![];
    let mut pos = 0;
    let attr_re =
        regex::Regex::new(r#"([^\s=/>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?"#).unwrap();
    let lower = text.to_ascii_lowercase();
    while pos < text.len() {
        let Some(offset) = text[pos..].find('<') else {
            break;
        };
        let start = pos + offset;
        if text[start..].starts_with("<!--") {
            let Some(end) = text[start + 4..].find("-->") else {
                return Err(invalid("unclosed generated HTML comment"));
            };
            pos = start + 4 + end + 3;
            continue;
        }
        let mut quote = None;
        let mut end = None;
        for (i, c) in text[start + 1..].char_indices() {
            if let Some(q) = quote {
                if c == q {
                    quote = None
                }
            } else if c == '\'' || c == '"' {
                quote = Some(c)
            } else if c == '>' {
                end = Some(start + 1 + i + 1);
                break;
            }
        }
        let Some(end) = end else {
            return Err(invalid("unclosed generated HTML tag"));
        };
        pos = end;
        let body = text[start + 1..end - 1].trim();
        if body.starts_with(['!', '?']) {
            continue;
        }
        let closing = body.starts_with('/');
        let body = body.trim_start_matches('/');
        let tag = body
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if tag.is_empty() {
            continue;
        }
        if closing {
            if stack.last().is_some_and(|n| n.tag == tag) {
                let mut node = stack.pop().unwrap();
                node.stop = start;
                node.end = end;
                nodes.push(node);
            }
            continue;
        }
        if [
            "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param",
            "source", "track", "wbr",
        ]
        .contains(&tag.as_str())
            || body.ends_with('/')
        {
            continue;
        }
        let mut attrs = BTreeMap::new();
        for cap in attr_re.captures_iter(&body[tag.len()..]) {
            let name = cap[1].to_ascii_lowercase();
            let v = cap
                .get(2)
                .or_else(|| cap.get(3))
                .or_else(|| cap.get(4))
                .map(|m| m.as_str())
                .unwrap_or("");
            attrs.insert(name, v.to_owned());
        }
        stack.push(Node {
            tag: tag.clone(),
            attrs,
            start,
            content: end,
            stop: 0,
            end: 0,
        });
        if tag == "script" || tag == "style" {
            let needle = format!("</{tag}");
            if let Some(offset) = lower[pos..].find(&needle) {
                pos += offset;
            } else {
                return Err(invalid("unclosed generated HTML raw-text element"));
            }
        }
    }
    Ok(nodes)
}
fn bilingual(zh: &str, en: &str) -> String {
    format!("<span class=\"zh\">{zh}</span><span class=\"en\">{en}</span>")
}
pub fn adapt_film_page(text: &str, work: &Value) -> Result<String> {
    if !text.contains("content=\"tbook film\"") || text.contains("data-mathesis-media=\"1\"") {
        return Ok(text.into());
    }
    let nodes = elements(text)?;
    let mut edits = vec![];
    let title = bilingual("视频讲解", "Video explanation");
    for n in &nodes {
        let class = n.attrs.get("class").map(String::as_str).unwrap_or("");
        let has = |c: &str| class.split_whitespace().any(|v| v == c);
        let r = if n.tag == "section" && has("hero") || has("pill") {
            Some(String::new())
        } else if n.tag == "h1" && has("logo") {
            Some(format!("<h1 class=\"logo\">{title}</h1>"))
        } else if has("tagline") {
            Some(format!(
                "<div class=\"tagline\">{}</div>",
                bilingual("从问题到关键思路", "From the question to the key idea")
            ))
        } else if n.tag == "p" && has("meta") {
            Some(format!(
                "<p class=\"meta\">{}</p>",
                bilingual(
                    "英文旁白 · 中英双语字幕",
                    "English narration · Chinese and English subtitles"
                )
            ))
        } else if n.tag == "p" && has("kicker") {
            let duration: Vec<_> = nodes
                .iter()
                .filter(|d| {
                    d.tag == "span"
                        && d.attrs
                            .get("class")
                            .is_some_and(|c| c.split_whitespace().any(|c| c == "dur"))
                        && n.content <= d.start
                        && d.end <= n.stop
                })
                .collect();
            require(
                duration.len() == 1,
                "film page has no unambiguous narrated duration",
            )?;
            Some(format!(
                "<p class=\"kicker\">{title} · {}</p>",
                &text[duration[0].start..duration[0].end]
            ))
        } else if n.tag == "div" && has("lean") {
            let headings: Vec<_> = nodes
                .iter()
                .filter(|h| h.tag == "h4" && n.content <= h.start && h.end <= n.stop)
                .collect();
            require(
                headings.len() == 1,
                "film page proof sources have no unambiguous heading",
            )?;
            let h = headings[0];
            Some(format!(
                "<details class=\"lean\">{}<summary>{}</summary>{}</details>",
                &text[n.content..h.start],
                bilingual("查看形式化依据", "Formal proof sources"),
                &text[h.end..n.stop]
            ))
        } else if n.tag == "footer" && has("foot") {
            let authors: Vec<_> = array(&work["authors"])?
                .iter()
                .map(|a| string(&a["name"]).map(html))
                .collect::<Result<_>>()?;
            Some(format!(
                "<footer class=\"foot\"><span>{}</span><span>Mathesis · {}</span></footer>",
                authors.join(" · "),
                html(string(&work["license"])?)
            ))
        } else if n.tag == "title" {
            Some("<title>视频讲解 · Mathesis</title>".into())
        } else {
            None
        };
        if let Some(r) = r {
            edits.push((n.start, n.end, r));
        }
    }
    edits.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    let mut accepted: Vec<(usize, usize, String)> = vec![];
    for edit in edits {
        if accepted.last().is_none_or(|a| edit.0 >= a.1) {
            accepted.push(edit)
        }
    }
    let mut result = text.to_owned();
    for (start, end, r) in accepted.into_iter().rev() {
        result.replace_range(start..end, &r)
    }
    for (lang, title) in [
        ("zh", "视频讲解 · Mathesis"),
        ("en", "Video explanation · Mathesis"),
    ] {
        let re = regex::Regex::new(&format!(r#"data-title-{lang}="[^"]*""#)).unwrap();
        result = re
            .replacen(&result, 1, format!("data-title-{lang}=\"{title}\""))
            .into_owned();
    }
    Ok(result.replacen("<html ", "<html data-mathesis-media=\"1\" ", 1))
}
pub fn adapted(
    out: &Path,
    slug: &str,
    work: &Value,
) -> Result<Option<(std::path::PathBuf, String)>> {
    let path = safe(out, &format!("{slug}/films/index.html"))?;
    if !path.is_file() {
        return Ok(None);
    }
    let original = fs::read_to_string(&path)?;
    let updated = adapt_film_page(&original, work)?;
    Ok(if original == updated {
        None
    } else {
        Some((path, updated))
    })
}
