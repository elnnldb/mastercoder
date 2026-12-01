//! Run a single dsmaster lab by id: `cargo lab 00-01`
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

fn workspace_root() -> PathBuf {
    // scripts/cargo-lab → scripts → dsmaster
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn package_name(crate_dir: &Path) -> Option<String> {
    let toml = fs::read_to_string(crate_dir.join("Cargo.toml")).ok()?;
    for line in toml.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("name = \"") {
            return Some(rest.trim_end_matches('"').to_string());
        }
    }
    None
}

fn find_lab(root: &Path, id: &str) -> Option<(String, String)> {
    let norm = id.replace('-', "_");
    let prefix = format!("lab_{norm}");
    for entry in fs::read_dir(root).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !(name.len() >= 3
            && name.as_bytes()[0].is_ascii_digit()
            && name.as_bytes()[1].is_ascii_digit()
            && name.as_bytes()[2] == b'-')
        {
            continue;
        }
        let src = entry.path().join("src");
        if !src.is_dir() {
            continue;
        }
        for file in fs::read_dir(&src).ok()? {
            let file = file.ok()?;
            let fname = file.file_name();
            let fname = fname.to_string_lossy();
            if !fname.starts_with(&prefix) || !fname.ends_with(".rs") {
                continue;
            }
            // exact: lab_00_01_*.rs or lab_00_01.rs — reject lab_00_010_...
            let stem = fname.trim_end_matches(".rs");
            if stem != prefix && !stem.starts_with(&(prefix.clone() + "_")) {
                continue;
            }
            let pkg = package_name(&entry.path())?;
            return Some((pkg, stem.to_string()));
        }
    }
    None
}

fn main() {
    let id = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: cargo lab <id>   e.g. cargo lab 00-01");
        process::exit(1);
    });

    let root = workspace_root();
    let Some((pkg, filter)) = find_lab(&root, &id) else {
        eprintln!("No lab found for id: {id}");
        process::exit(1);
    };

    println!("Running {pkg} :: {filter}");
    let status = Command::new("cargo")
        .current_dir(&root)
        .args(["test", "-p", &pkg, &filter, "--", "--nocapture"])
        .status()
        .expect("failed to spawn cargo test");

    process::exit(status.code().unwrap_or(1));
}
