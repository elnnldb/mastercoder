//! Lab 01-01 — Cargo.lock-like parse
//!
//! **WHY:** SCA inventory starts from lockfile package identity.
//! **WORKED EXAMPLE:** Parse `name = "x"` / `version = "y"` TOML-ish lines → DepIR.
//! **HARD MODE:** Wipe; rebuild DepIR + parse_cargo_lock_package.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.
//! FIDELITY: synthetic TOML lines — not a full Cargo.lock parser.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepIR {
    pub name: String,
    pub version: String,
    pub ecosystem: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingField,
}

pub fn parse_cargo_lock_package(block: &str) -> Result<DepIR, ParseError> {
    let t = block.trim();
    if t.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut name = None;
    let mut version = None;
    for line in t.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("name = \"") {
            name = rest.strip_suffix('"').map(|s| s.to_string());
        } else if let Some(rest) = line.strip_prefix("version = \"") {
            version = rest.strip_suffix('"').map(|s| s.to_string());
        }
    }
    match (name, version) {
        (Some(n), Some(v)) if !n.is_empty() && !v.is_empty() => Ok(DepIR {
            name: n,
            version: v,
            ecosystem: "cargo".into(),
        }),
        _ => Err(ParseError::MissingField),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_name_version() {
        let b = "name = \"serde\"\nversion = \"1.0.0\"";
        let d = parse_cargo_lock_package(b).unwrap();
        assert_eq!(d.name, "serde");
        assert_eq!(d.version, "1.0.0");
        assert_eq!(d.ecosystem, "cargo");
    }

    #[test]
    fn empty_or_partial_fails() {
        assert_eq!(parse_cargo_lock_package(""), Err(ParseError::Empty));
        assert_eq!(
            parse_cargo_lock_package("name = \"only\""),
            Err(ParseError::MissingField)
        );
    }
}
