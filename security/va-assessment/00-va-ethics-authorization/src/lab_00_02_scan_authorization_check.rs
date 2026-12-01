//! Lab 00-02 — Target in written scope
//!
//! **WHY:** Even with RoE, every host/IP must be explicitly in authorized scope.
//! **WORKED EXAMPLE:** `target_authorized` checks host against engagement scope list.
//! **HARD MODE:** Wipe; rebuild exact-match + CIDR-prefix sketch.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_00_01_roe_scan_gate::ScanEngagement;

/// Exact host match or simple prefix match against scope entries (fixture-friendly).
pub fn target_authorized(eng: &ScanEngagement, target: &str) -> bool {
    eng.cidrs_or_hosts.iter().any(|s| {
        if s == target {
            return true;
        }
        // Fixture sketch: "10.0.0.0/24" authorizes targets starting with "10.0.0."
        if let Some((net, _)) = s.split_once('/') {
            if s.ends_with("/24") && net.ends_with(".0") {
                let stem = &net[..net.len() - 1]; // "10.0.0."
                return target.starts_with(stem);
            }
        }
        false
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_00_01_roe_scan_gate::ScanEngagement;

    fn eng(scope: &[&str]) -> ScanEngagement {
        ScanEngagement {
            client: "Acme".into(),
            cidrs_or_hosts: scope.iter().map(|s| (*s).to_string()).collect(),
            start_date: "2026-01-01".into(),
            end_date: "2026-01-07".into(),
            written_auth: true,
            roe_accepted: true,
        }
    }

    #[test]
    fn exact_host_in_scope() {
        let e = eng(&["web.lab.example.test"]);
        assert!(target_authorized(&e, "web.lab.example.test"));
        assert!(!target_authorized(&e, "db.lab.example.test"));
    }

    #[test]
    fn slash24_prefix_sketch() {
        let e = eng(&["10.0.0.0/24"]);
        assert!(target_authorized(&e, "10.0.0.42"));
        assert!(!target_authorized(&e, "10.0.1.42"));
    }
}
