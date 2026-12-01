//! Lab 15-01 — Counts by severity
//!
//! **WHY:** Executive reports lead with severity histograms.
//! **WORKED EXAMPLE:** count_by_severity over finding severities.
//! **HARD MODE:** Wipe; rebuild SeverityCounts.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sev {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

pub fn count_by_severity(items: &[Sev]) -> BTreeMap<Sev, usize> {
    let mut m = BTreeMap::new();
    for s in items {
        *m.entry(*s).or_insert(0) += 1;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let items = [Sev::High, Sev::High, Sev::Critical, Sev::Low];
        let c = count_by_severity(&items);
        assert_eq!(c.get(&Sev::High), Some(&2));
        assert_eq!(c.get(&Sev::Critical), Some(&1));
        assert_eq!(c.get(&Sev::Medium), None);
    }
}
