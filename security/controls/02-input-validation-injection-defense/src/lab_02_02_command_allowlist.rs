//! Lab 02-02 — Command-arg allowlist defense
//!
//! **WHY:** Shelling out with user strings is dangerous; allowlist argv tokens.
//! **WORKED EXAMPLE:** Only `convert` with `--resize` and numeric size.
//! **HARD MODE:** Rebuild argv builder; no shell=True ever.
//! DEFENSIVE ONLY.

use std::collections::HashSet;

fn safe_binaries() -> HashSet<&'static str> {
    HashSet::from(["convert", "identify"])
}

fn size_ok(size: &str) -> bool {
    let parts: Vec<_> = size.split('x').collect();
    if parts.len() != 2 { return false; }
    parts.iter().all(|p| {
        !p.is_empty() && p.len() <= 5 && p.chars().all(|c| c.is_ascii_digit())
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeArgv {
    pub argv: Vec<String>,
}

#[derive(Debug)]
pub struct CommandDefenseError(pub &'static str);

pub fn build_resize_argv(binary: &str, size: &str, src: &str, dst: &str) -> Result<SafeArgv, CommandDefenseError> {
    if !safe_binaries().contains(binary) {
        return Err(CommandDefenseError("binary not allowlisted"));
    }
    if !size_ok(size) {
        return Err(CommandDefenseError("size not allowlisted"));
    }
    for path in [src, dst] {
        if path.starts_with('-') || (!path.contains('/') && path.contains("..")) {
            return Err(CommandDefenseError("suspicious path"));
        }
        if path.chars().any(|c| ";|&`$".contains(c) || c == '\n') {
            return Err(CommandDefenseError("metachar in path"));
        }
    }
    Ok(SafeArgv {
        argv: vec![binary.into(), src.into(), "-resize".into(), size.into(), dst.into()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_argv() {
        let a = build_resize_argv("convert", "100x100", "/tmp/a.png", "/tmp/b.png").unwrap();
        assert_eq!(a.argv, vec!["convert", "/tmp/a.png", "-resize", "100x100", "/tmp/b.png"]);
    }

    #[test]
    fn reject_binary() {
        assert!(build_resize_argv("bash", "100x100", "/tmp/a.png", "/tmp/b.png").is_err());
    }

    #[test]
    fn reject_metachar_path() {
        assert!(build_resize_argv("convert", "100x100", "/tmp/a.png;rm", "/tmp/b.png").is_err());
    }
}
