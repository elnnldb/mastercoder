//! Lab 01-02 — package-lock–like parse
//!
//! **WHY:** Multi-ecosystem SCA needs a shared DepIR from npm-style locks too.
//! **WORKED EXAMPLE:** Parse `"name":"x","version":"y"` JSON-ish object line → DepIR.
//! **HARD MODE:** Wipe; rebuild parse_npm_lock_package.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.
//! FIDELITY: synthetic single-object lines — not a full package-lock.json parser.

use crate::lab_01_01_cargo_lock_lines::{DepIR, ParseError};

fn json_string_field(obj: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\":\"", key);
    let start = obj.find(&needle)? + needle.len();
    let rest = &obj[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

pub fn parse_npm_lock_package(line: &str) -> Result<DepIR, ParseError> {
    let t = line.trim();
    if t.is_empty() {
        return Err(ParseError::Empty);
    }
    let name = json_string_field(t, "name");
    let version = json_string_field(t, "version");
    match (name, version) {
        (Some(n), Some(v)) if !n.is_empty() && !v.is_empty() => Ok(DepIR {
            name: n,
            version: v,
            ecosystem: "npm".into(),
        }),
        _ => Err(ParseError::MissingField),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jsonish() {
        let d = parse_npm_lock_package("{\"name\":\"lodash\",\"version\":\"4.17.21\"}").unwrap();
        assert_eq!(d.name, "lodash");
        assert_eq!(d.version, "4.17.21");
        assert_eq!(d.ecosystem, "npm");
    }

    #[test]
    fn missing_fails() {
        assert_eq!(
            parse_npm_lock_package("{\"name\":\"x\"}"),
            Err(ParseError::MissingField)
        );
    }
}
