use crate::util::*;
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::Path};

pub const AREA: &str = "lean";
pub const REGISTRY: &str = "lean/targets.json";
pub const REGISTRY_SIZE_LIMIT: u64 = 32 * 1024 * 1024;
pub const GUIDE: &str = "docs/layer-mathesis/CONTRIBUTE.md";
pub const BOARD: &str =
    "https://mathesis-omega-research.apps.chrono-ai.fun/formalizations?view=list";
const WORKFLOWS: [&str; 2] = [
    ".github/workflows/paper-proof.yml",
    ".github/workflows/paper-publish.yml",
];

pub fn workflow_path(name: &str) -> bool {
    WORKFLOWS.contains(&name)
}

pub fn owned_path(name: &str) -> bool {
    name == AREA
        || name.starts_with("lean/")
        || WORKFLOWS
            .iter()
            .any(|path| Path::new(path).starts_with(name))
}

// Read-only projection of the harness registry for the book page. The harness
// owns target admission and receipt verification. The board owns proof display.
#[derive(Deserialize)]
struct Registry {
    schema: String,
    repository: String,
    branch: String,
    primary: Option<String>,
    targets: BTreeMap<String, Target>,
}

#[derive(Deserialize)]
struct Target {
    kind: Kind,
    state: State,
    source: Source,
    reading: Reading,
    target_digest: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    WrittenResult,
    OpenQuestion,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum State {
    Preparing,
    Ready,
}

#[derive(Deserialize)]
struct Source {
    revision: String,
    path: String,
    sha256: String,
    locator: String,
    authors: Vec<String>,
    prior_credit: String,
}

#[derive(Deserialize)]
struct Reading {
    en: Edition,
    zh: Edition,
}

#[derive(Deserialize)]
struct Edition {
    title: String,
    statement: String,
    value: String,
}

fn url_path(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn link(url: &str, label: &str) -> String {
    format!("<a href=\"{}\">{}</a>", html(url), html(label))
}

fn target_panel(
    repo: &str,
    branch: &str,
    id: &str,
    target: &Target,
    primary: bool,
) -> Result<String> {
    require(
        matches(r"^[A-Za-z0-9_-]{1,100}$", id)
            && matches(r"^[a-f0-9]{64}$", &target.target_digest)
            && matches(r"^[a-f0-9]{64}$", &target.source.sha256)
            && matches(r"^[a-fA-F0-9]{40}$", &target.source.revision)
            && relative(&target.source.path)
            && !target.source.path.chars().any(char::is_control),
        "unsafe paper target id, digest or source link",
    )?;
    let labels = match target.kind {
        Kind::WrittenResult => "Written result · 书面结果",
        Kind::OpenQuestion => "Open question in the source · 原文开放问题",
    };
    let status = match target.state {
        State::Preparing => "Statement in preparation · 命题准备中",
        State::Ready => "Ready in the paper registry · 论文清单已开放",
    };
    let repository = format!("https://github.com/{repo}");
    let target_link = link(
        &format!("{repository}/blob/{branch}/lean/targets/{id}/Target.lean"),
        "Lean target · Lean 命题",
    );
    let source_link = link(
        &format!(
            "{repository}/blob/{}/{}",
            target.source.revision,
            url_path(&target.source.path)
        ),
        "Pinned paper source · 固定版本原文",
    );
    let evidence = link(
        &format!("{BOARD}&target={}%2F{id}", repo.replace('/', "%2F")),
        "Target and CI evidence on Mathesis · Mathesis 命题与 CI 凭据",
    );
    let action = match target.state {
        State::Ready => {
            let pull = link(
                &format!("{repository}/compare"),
                "Open a proof PR · 提交证明 PR",
            );
            format!(
                "<p lang=\"en\">If still available, submit the solution and any helpers in <code>lean/proofs/{id}/</code> in one PR.</p>\
                 <p lang=\"zh\">若仍可参与，请在 <code>lean/proofs/{id}/</code> 中提交证明与辅助文件，每个 PR 只处理一项命题。</p>\
                 <p>{pull}</p>",
            )
        }
        State::Preparing => String::new(),
    };
    let main = if primary {
        " · Main target · 主命题"
    } else {
        ""
    };
    let mut content = format!(
        "<article id=\"paper-target-{id}\"><h3><span lang=\"en\">{}</span> · <span lang=\"zh\">{}</span></h3>\
         <p>{labels} · {status}{main}</p>",
        html(&target.reading.en.title),
        html(&target.reading.zh.title)
    );
    for (lang, edition) in [("en", &target.reading.en), ("zh", &target.reading.zh)] {
        let label = if lang == "en" {
            "Exact statement and significance"
        } else {
            "确切命题与数学意义"
        };
        content.push_str(&format!(
            "<details lang=\"{lang}\"><summary>{label}</summary><p>{}</p><p>{}</p></details>",
            html(&edition.statement),
            html(&edition.value)
        ));
    }
    content.push_str(&format!(
        "<p>{target_link} · {source_link} · {} · {}</p><p>{evidence}</p>{action}\
         <details><summary>Source credit and digests · 原文署名与哈希</summary><p>{}</p>\
         <p>Source SHA-256 · 原文 <code>{}</code></p><p>Target SHA-256 · 命题 <code>{}</code></p></details></article>",
        html(&target.source.locator),
        html(&target.source.authors.join(", ")),
        html(&target.source.prior_credit),
        target.source.sha256,
        target.target_digest,
    ));
    Ok(content)
}

fn render_panel(root: &Path, repo: &str) -> Result<Option<String>> {
    let registry_path = safe(root, REGISTRY)?;
    if !present(&registry_path) {
        return Ok(None);
    }
    let metadata = fs::metadata(&registry_path)?;
    require(
        metadata.is_file() && metadata.len() <= REGISTRY_SIZE_LIMIT,
        "paper target registry must be a regular layout-sized file",
    )?;
    let registry: Registry = serde_json::from_slice(&fs::read(&registry_path)?)?;
    require(
        registry.schema == "mathesis.paper-targets.v1"
            && registry.repository.eq_ignore_ascii_case(repo)
            && matches(r"^[A-Za-z0-9-]+/[A-Za-z0-9._-]+$", repo)
            && relative(&registry.branch)
            && matches(r"^[A-Za-z0-9._/-]+$", &registry.branch)
            && registry
                .primary
                .as_ref()
                .is_none_or(|id| registry.targets.contains_key(id)),
        "paper proof registry does not match the paper site",
    )?;
    if registry.targets.is_empty() {
        return Ok(None);
    }
    // Use the registered repository spelling in the global target identity.
    let repo = &registry.repository;
    let repository = format!("https://github.com/{repo}");
    let branch = format!("refs/heads/{}", registry.branch);
    let mut panel = format!(
        "<section class=\"sec panel\" id=\"paper-proof-targets\" aria-labelledby=\"paper-proof-heading\">\
         <h2 id=\"paper-proof-heading\">Paper proof targets · 论文证明命题</h2><p>{} · {}</p>",
        link(&format!("{repository}/blob/{branch}/{GUIDE}"), "Contribute a proof · 提交证明"),
        link(BOARD, "Mathesis task pool and leaderboard · 总任务榜与贡献榜"),
    );
    let ordered = registry
        .primary
        .iter()
        .map(|id| (id, &registry.targets[id]))
        .chain(
            registry
                .targets
                .iter()
                .filter(|(id, _)| Some(*id) != registry.primary.as_ref()),
        );
    for (id, target) in ordered {
        panel.push_str(&target_panel(
            repo,
            &branch,
            id,
            target,
            Some(id) == registry.primary.as_ref(),
        )?);
    }
    panel.push_str("</section>");
    Ok(Some(panel))
}

pub fn landing(root: &Path, repo: &str, page: &Path) -> Result<Option<String>> {
    let panel = render_panel(root, repo)?;
    let html = fs::read_to_string(page)?;
    let before = "<!-- mathesis-paper-proof-targets:start -->";
    let after = "<!-- mathesis-paper-proof-targets:end -->";
    let (base, replaced) = match html.split_once(before) {
        Some((prefix, rest)) => {
            let (_, suffix) = rest
                .split_once(after)
                .ok_or_else(|| invalid("invalid paper proof panel marker"))?;
            (format!("{prefix}{suffix}"), true)
        }
        None => (html, false),
    };
    let Some(panel) = panel else {
        return Ok(replaced.then_some(base));
    };
    let position = base
        .rfind("</main>")
        .ok_or_else(|| invalid("book landing has no main element for the proof panel"))?;
    Ok(Some(format!(
        "{}{before}{panel}{after}{}",
        &base[..position],
        &base[position..]
    )))
}
