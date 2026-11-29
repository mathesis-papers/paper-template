use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Component, Path, PathBuf},
    process::{Command, Output},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(String),
    #[error("filesystem: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("TOML: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("{program} failed ({status}): {detail}")]
    External {
        program: String,
        status: String,
        detail: String,
    },
}
pub type Result<T> = std::result::Result<T, Error>;
pub fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
pub fn require(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(invalid(message))
    }
}
pub fn string(v: &Value) -> Result<&str> {
    v.as_str()
        .ok_or_else(|| invalid(format!("expected string, got {v}")))
}
pub fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| invalid("expected array"))
}
pub fn object(v: &Value) -> Result<&Map<String, Value>> {
    v.as_object().ok_or_else(|| invalid("expected object"))
}
pub fn strings(v: &Value) -> Result<Vec<String>> {
    array(v)?
        .iter()
        .map(|v| Ok(string(v)?.to_owned()))
        .collect()
}
pub fn json(path: &Path) -> Result<Value> {
    let bytes = fs::read(path).map_err(|e| invalid(format!("{}: {e}", path.display())))?;
    serde_json::from_slice(&bytes).map_err(|e| invalid(format!("{}: {e}", path.display())))
}
pub fn sorted(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<_> = m.keys().collect();
            keys.sort();
            Value::Object(
                keys.into_iter()
                    .map(|k| (k.clone(), sorted(&m[k])))
                    .collect(),
            )
        }
        Value::Array(a) => Value::Array(a.iter().map(sorted).collect()),
        _ => v.clone(),
    }
}
pub fn json_bytes(v: &Value) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(&sorted(v))?;
    bytes.push(b'\n');
    Ok(bytes)
}
pub fn write_json(path: &Path, v: &Value) -> Result<()> {
    write(path, json_bytes(v)?)
}
pub fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)?;
    Ok(())
}
pub fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn digest(path: &Path) -> Result<String> {
    Ok(hash(&fs::read(path)?))
}
pub fn matches(pattern: &str, value: &str) -> bool {
    regex::Regex::new(pattern)
        .expect("constant regex")
        .is_match(value)
}
pub fn slug(value: &str) -> bool {
    matches(r"^[a-z0-9]+(?:-[a-z0-9]+)*$", value)
}
pub fn relative(name: &str) -> bool {
    !name.is_empty()
        && !name.contains('\\')
        && !name.starts_with('/')
        && name
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != ".." && p != ".git")
        && Path::new(name)
            .components()
            .all(|p| matches!(p, Component::Normal(_)))
}
/// Reject symlinks in every ancestor, including nonexistent output destinations.
pub fn safe(root: &Path, name: &str) -> Result<PathBuf> {
    require(relative(name), format!("unsafe generated path: {name:?}"))?;
    require(
        !fs::symlink_metadata(root)?.file_type().is_symlink(),
        "linked root",
    )?;
    let mut path = root.to_owned();
    for part in name.split('/') {
        path.push(part);
        match fs::symlink_metadata(&path) {
            Ok(m) => require(
                !m.file_type().is_symlink(),
                format!("linked generated path or parent: {name}"),
            )?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(path)
}
pub fn present(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}
pub fn list(path: &Path) -> Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![]);
    }
    let mut paths = fs::read_dir(path)?
        .map(|r| r.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.sort();
    Ok(paths)
}
pub fn entries(root: &Path) -> Result<Vec<PathBuf>> {
    if !root.exists() {
        return Ok(vec![]);
    }
    walkdir::WalkDir::new(root)
        .min_depth(1)
        .follow_links(false)
        .sort_by_file_name()
        .into_iter()
        .map(|r| {
            r.map(|e| e.path().to_owned())
                .map_err(|e| invalid(e.to_string()))
        })
        .collect()
}
pub fn run(cmd: &mut Command) -> Result<Output> {
    let program = format!("{:?}", cmd.get_program());
    let output = cmd
        .output()
        .map_err(|e| invalid(format!("cannot run {program}: {e}")))?;
    if !output.status.success() {
        return Err(Error::External {
            program,
            status: output.status.to_string(),
            detail: format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ),
        });
    }
    Ok(output)
}
pub fn tbook(root: &Path, args: &[&str]) -> Result<Output> {
    require(
        root.join("tbook").is_file(),
        "installed ./tbook entrypoint is absent; update upstream before continuing",
    )?;
    run(Command::new(root.join("tbook"))
        .args(args)
        .current_dir(root)
        .env("TBOOK_ROOT", root))
}
pub fn html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
/// A rename is normally atomic; fall back to a checked copy only across filesystems.
pub fn move_path(source: &Path, target: &Path) -> Result<()> {
    require(
        !present(target),
        format!("archive collision: {}", target.display()),
    )?;
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    match fs::rename(source, target) {
        Ok(()) => Ok(()),
        Err(e) if e.raw_os_error() == Some(18) => {
            if fs::symlink_metadata(source)?.file_type().is_symlink() {
                return Err(invalid("cannot copy a symlink across filesystems; choose an archive on the same filesystem"));
            }
            if source.is_dir() {
                fs::create_dir(target)?;
                for p in entries(source)? {
                    let dest =
                        target.join(p.strip_prefix(source).map_err(|e| invalid(e.to_string()))?);
                    let m = fs::symlink_metadata(&p)?;
                    require(
                        !m.file_type().is_symlink(),
                        "cannot archive linked trees across filesystems",
                    )?;
                    if m.is_dir() {
                        fs::create_dir_all(dest)?;
                    } else {
                        fs::copy(&p, &dest)?;
                        require(digest(&p)? == digest(&dest)?, "archive copy differs")?;
                    }
                }
                fs::remove_dir_all(source)?;
            } else {
                fs::copy(source, target)?;
                require(digest(source)? == digest(target)?, "archive copy differs")?;
                fs::remove_file(source)?;
            }
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}
