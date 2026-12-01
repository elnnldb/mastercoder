//! Lab 16-02 — Compliance gap report
//!
//! **WHY:** Show which required evidence is missing.
//! **WORKED EXAMPLE:** need audit_log but absent → gap.
//! **HARD MODE:** Rebuild gap reporter.
//! DEFENSIVE ONLY.

use crate::lab_16_01_control_map::controls;
use std::collections::{BTreeMap, HashSet};

pub fn gaps(
    present_evidence: &HashSet<&str>,
    control_list: Option<&[&str]>,
) -> BTreeMap<String, Vec<String>> {
    let ctrls = controls();
    let targets: Vec<&str> = match control_list {
        Some(c) => c.to_vec(),
        None => ctrls.keys().copied().collect(),
    };
    let mut out = BTreeMap::new();
    for c in targets {
        let mut missing: Vec<String> = ctrls
            .get(c)
            .into_iter()
            .flatten()
            .copied()
            .filter(|e| !present_evidence.contains(e))
            .map(str::to_string)
            .collect();
        missing.sort();
        if !missing.is_empty() {
            out.insert(c.to_string(), missing);
        }
    }
    out
}

pub fn compliant(present_evidence: &HashSet<&str>) -> bool {
    gaps(present_evidence, None).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_16_01_control_map::controls;

    #[test]
    fn gap_report() {
        let present: HashSet<&str> = HashSet::new();
        let g = gaps(&present, Some(&["logging"]));
        let mut expected: Vec<_> = controls()["logging"].iter().copied().map(str::to_string).collect();
        expected.sort();
        assert_eq!(g["logging"], expected);
        let mut all_ev: HashSet<&str> = HashSet::new();
        for ev in controls().values() {
            all_ev.extend(ev.iter().copied());
        }
        assert!(compliant(&all_ev));
    }
}
