//! Lab 07-01 — CVSS v3.1 vector parse
//!
//! **WHY:** Findings carry CVSS vector strings that must parse into metrics.
//! **WORKED EXAMPLE:** parse `CVSS:3.1/AV:N/...` into version + BTreeMap.
//! **HARD MODE:** Wipe; rebuild parse_cvss_vector.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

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
        let v = parse_cvss_vector("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:N").unwrap();
        assert_eq!(v.version, "3.1");
        assert_eq!(v.metrics.get("AV").map(String::as_str), Some("N"));
        assert_eq!(v.metrics.get("C").map(String::as_str), Some("H"));
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_cvss_vector("not-a-vector").is_err());
    }
}
