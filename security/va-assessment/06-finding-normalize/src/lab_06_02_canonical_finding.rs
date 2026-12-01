//! Lab 06-02 — Raw → canonical Finding
//!
//! **WHY:** Triage and reporting need a stable Finding schema.
//! **WORKED EXAMPLE:** normalize_finding maps raw → Finding.
//! **HARD MODE:** Wipe; rebuild normalize_finding.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_06_01_raw_finding::RawFinding;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub plugin_id: u32,
    pub asset_host: String,
    pub port: Option<u16>,
    pub severity: Severity,
    pub cves: Vec<String>,
    pub title: String,
}

pub fn parse_severity(s: &str) -> Severity {
    match s.trim().to_ascii_lowercase().as_str() {
        "info" | "informational" => Severity::Info,
        "low" => Severity::Low,
        "medium" | "med" => Severity::Medium,
        "high" => Severity::High,
        "critical" | "crit" => Severity::Critical,
        _ => Severity::Unknown,
    }
}

pub fn normalize_finding(raw: &RawFinding) -> Finding {
    let cves = if raw.cve_csv.trim().is_empty() {
        vec![]
    } else {
        raw.cve_csv
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    };
    Finding {
        plugin_id: raw.plugin_id,
        asset_host: raw.host.clone(),
        port: raw.port,
        severity: parse_severity(&raw.severity_raw),
        cves,
        title: raw.synopsis.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes() {
        let raw = RawFinding {
            plugin_id: 7,
            host: "h1".into(),
            port: Some(22),
            severity_raw: "Critical".into(),
            cve_csv: "CVE-1, CVE-2".into(),
            synopsis: "Synthetic SSH metadata".into(),
        };
        let f = normalize_finding(&raw);
        assert_eq!(f.severity, Severity::Critical);
        assert_eq!(f.cves, vec!["CVE-1".to_string(), "CVE-2".to_string()]);
        assert_eq!(f.asset_host, "h1");
    }
}
