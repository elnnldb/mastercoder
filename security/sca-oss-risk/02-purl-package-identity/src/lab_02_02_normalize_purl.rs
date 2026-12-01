//! Lab 02-02 — Normalize PURL
//!
//! **WHY:** Matching fails when type/name casing or whitespace drifts.
//! **WORKED EXAMPLE:** Lowercase type + name; keep version; reject malformed.
//! **HARD MODE:** Wipe; rebuild normalize_purl.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormError {
    Empty,
    BadPrefix,
    MissingAt,
}

pub fn normalize_purl(raw: &str) -> Result<String, NormError> {
    let t = raw.trim();
    if t.is_empty() {
        return Err(NormError::Empty);
    }
    let rest = t.strip_prefix("pkg:").ok_or(NormError::BadPrefix)?;
    let (ty_name, ver) = rest.split_once('@').ok_or(NormError::MissingAt)?;
    let (ty, name) = ty_name.split_once('/').ok_or(NormError::BadPrefix)?;
    if ty.is_empty() || name.is_empty() || ver.is_empty() {
        return Err(NormError::BadPrefix);
    }
    Ok(format!(
        "pkg:{}/{}@{}",
        ty.to_ascii_lowercase(),
        name.to_ascii_lowercase(),
        ver
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercases_type_and_name() {
        assert_eq!(
            normalize_purl("pkg:Cargo/Serde@1.0.0").unwrap(),
            "pkg:cargo/serde@1.0.0"
        );
    }

    #[test]
    fn rejects_bad() {
        assert_eq!(normalize_purl(""), Err(NormError::Empty));
        assert_eq!(normalize_purl("cargo/x@1"), Err(NormError::BadPrefix));
        assert_eq!(normalize_purl("pkg:cargo/x"), Err(NormError::MissingAt));
    }
}
