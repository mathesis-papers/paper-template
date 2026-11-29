use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};
fn main() {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let mut paths = vec![
        "Cargo.toml".to_owned(),
        "Cargo.lock".to_owned(),
        "build.rs".to_owned(),
        "legacy-site-hooks.json".to_owned(),
    ];
    for entry in fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            paths.push(format!(
                "src/{}",
                path.file_name().unwrap().to_string_lossy()
            ));
        }
    }
    paths.sort();
    let mut digest = Sha256::new();
    for name in paths {
        println!("cargo:rerun-if-changed={name}");
        digest.update(name.as_bytes());
        digest.update(b"\n");
        digest.update(fs::read(root.join(name)).unwrap());
    }
    println!(
        "cargo:rustc-env=MATHESIS_LAYER_SOURCE_ID={:x}",
        digest.finalize()
    );
}
