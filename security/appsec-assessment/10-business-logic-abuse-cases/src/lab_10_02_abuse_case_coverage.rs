//! Lab 10-02 — Abuse-case coverage vs declared controls
//!
//! **WHY:** Map each abuse case to an implemented control id; flag uncovered cases.
//! **WORKED EXAMPLE:** coverage set difference.
//! **HARD MODE:** Wipe; rebuild coverage report.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use std::collections::BTreeSet;

use super::lab_10_01_abuse_case_catalog::AbuseCase;

pub fn uncovered<'a>(
    cases: &'a [AbuseCase],
    covered_ids: &BTreeSet<String>,
) -> Vec<&'a AbuseCase> {
    cases
        .iter()
        .filter(|c| !covered_ids.contains(&c.id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::lab_10_01_abuse_case_catalog::catalog;
    use super::*;

    #[test]
    fn partial_coverage() {
        let cases = catalog();
        let mut covered = BTreeSet::new();
        covered.insert("BL-01".into());
        covered.insert("BL-02".into());
        let gaps = uncovered(&cases, &covered);
        assert_eq!(gaps.len(), 2);
        assert!(gaps.iter().any(|c| c.id == "BL-03"));
    }
}
