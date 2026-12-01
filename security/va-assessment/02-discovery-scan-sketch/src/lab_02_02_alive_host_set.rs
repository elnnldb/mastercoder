//! Lab 02-02 — Alive host set from probes
//!
//! **WHY:** Discovery output is the set of hosts eligible for deeper vuln scans.
//! **WORKED EXAMPLE:** Filter ProbeResult list → BTreeSet of alive hosts.
//! **HARD MODE:** Wipe; rebuild alive_hosts.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use std::collections::BTreeSet;

use crate::lab_02_01_probe_fixture::ProbeResult;

pub fn alive_hosts(probes: &[ProbeResult]) -> BTreeSet<String> {
    probes
        .iter()
        .filter(|p| p.alive)
        .map(|p| p.host.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_02_01_probe_fixture::ProbeResult;

    #[test]
    fn filters_alive_only() {
        let probes = vec![
            ProbeResult {
                host: "a".into(),
                alive: true,
                rtt_ms: Some(1)
            },
            ProbeResult {
                host: "b".into(),
                alive: false,
                rtt_ms: None
            },
            ProbeResult {
                host: "c".into(),
                alive: true,
                rtt_ms: Some(3)
            },
        ];
        let set = alive_hosts(&probes);
        assert_eq!(set.len(), 2);
        assert!(set.contains("a"));
        assert!(set.contains("c"));
        assert!(!set.contains("b"));
    }
}
