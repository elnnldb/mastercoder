//! Lab 15-02 — Rollup by asset criticality
//!
//! **WHY:** Ops prioritize Critical findings on Critical assets first.
//! **WORKED EXAMPLE:** rollup (severity, asset_criticality) → counts.
//! **HARD MODE:** Wipe; rebuild rollup_matrix.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use std::collections::BTreeMap;

use crate::lab_15_01_severity_counts::Sev;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AssetCrit {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RollupKey {
    pub severity: Sev,
    pub asset_crit: AssetCrit,
}

pub fn rollup_matrix(rows: &[(Sev, AssetCrit)]) -> BTreeMap<RollupKey, usize> {
    let mut m = BTreeMap::new();
    for (sev, crit) in rows {
        let k = RollupKey {
            severity: *sev,
            asset_crit: *crit,
        };
        *m.entry(k).or_insert(0) += 1;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix() {
        let rows = [
            (Sev::Critical, AssetCrit::Critical),
            (Sev::Critical, AssetCrit::Critical),
            (Sev::High, AssetCrit::Low),
        ];
        let m = rollup_matrix(&rows);
        assert_eq!(
            m.get(&RollupKey {
                severity: Sev::Critical,
                asset_crit: AssetCrit::Critical
            }),
            Some(&2)
        );
        assert_eq!(
            m.get(&RollupKey {
                severity: Sev::High,
                asset_crit: AssetCrit::Low
            }),
            Some(&1)
        );
    }
}
