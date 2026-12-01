//! Lab 16-02 — Delta-new findings gate
//!
//! **WHY:** Continuous VA alerts on findings newly introduced since last baseline.
//! **WORKED EXAMPLE:** delta_new = current − previous (by finding key).
//! **HARD MODE:** Wipe; rebuild delta_new.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use std::collections::BTreeSet;

pub fn delta_new(previous: &BTreeSet<String>, current: &BTreeSet<String>) -> BTreeSet<String> {
    current.difference(previous).cloned().collect()
}

pub fn has_new_critical_gate(new_ids: &BTreeSet<String>, critical_ids: &BTreeSet<String>) -> bool {
    !new_ids.is_disjoint(critical_ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_and_gate() {
        let prev: BTreeSet<_> = ["F1".into(), "F2".into()].into();
        let curr: BTreeSet<_> = ["F2".into(), "F3".into(), "F4".into()].into();
        let neu = delta_new(&prev, &curr);
        assert_eq!(neu, BTreeSet::from(["F3".into(), "F4".into()]));
        let crit: BTreeSet<_> = ["F4".into()].into();
        assert!(has_new_critical_gate(&neu, &crit));
        let none: BTreeSet<String> = BTreeSet::new();
        assert!(!has_new_critical_gate(&neu, &none));
    }
}
