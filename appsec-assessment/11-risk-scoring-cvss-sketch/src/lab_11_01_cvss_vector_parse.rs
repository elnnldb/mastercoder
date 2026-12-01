//! Lab 11-01 — CVSS vector parse (educational)
//!
//! **WHY:** Understand CVSS vector fields for consistent severity communication.
//! **WORKED EXAMPLE:** parse `CVSS:3.1/AV:N/AC:L/...` into a map of metrics.
//! **HARD MODE:** Wipe; rebuild vector parser.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CvssVector {
    pub version: String,
    pub metrics: BTreeMap<String, String>,
}

pub fn parse_cvss_vector(s: &str) -> Result<CvssVector, String> {
    let mut parts = s.split('/');
    let ver = parts.next().ok_or_else(|| "empty vector".to_string())?;
    if !ver.starts_with("CVSS:") {
        return Err("missing CVSS: version prefix".into());
    }
    let version = ver.trim_start_matches("CVSS:").to_string();
    let mut metrics = BTreeMap::new();
    for p in parts {
        let (k, v) = p
            .split_once(':')
            .ok_or_else(|| format!("bad metric segment: {p}"))?;
        if k.is_empty() || v.is_empty() {
            return Err(format!("empty key/value in {p}"));
        }
        metrics.insert(k.to_string(), v.to_string());
    }
    if metrics.is_empty() {
        return Err("no metrics".into());
    }
    Ok(CvssVector { version, metrics })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_vector() {
        let v = parse_cvss_vector(
            "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:N",
        )
        .unwrap();
        assert_eq!(v.version, "3.1");
        assert_eq!(v.metrics.get("AV").map(String::as_str), Some("N"));
        assert_eq!(v.metrics.get("C").map(String::as_str), Some("H"));
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_cvss_vector("not-a-vector").is_err());
    }
}
