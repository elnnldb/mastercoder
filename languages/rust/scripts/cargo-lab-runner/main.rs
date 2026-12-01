//! Tiny wrapper so `cargo lab 00-01` works via `.cargo/config.toml` alias.
use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let id = env::args().nth(1);
    let Some(id) = id else {
        eprintln!("Usage: cargo lab <id>   e.g. cargo lab 00-01");
        return ExitCode::from(1);
    };

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script = manifest_dir
        .parent()
        .expect("scripts/")
        .join("run-lab.sh");

    let status = Command::new("bash")
        .arg(&script)
        .arg(&id)
        .status()
        .expect("failed to spawn run-lab.sh");

    ExitCode::from(status.code().unwrap_or(1) as u8)
}
