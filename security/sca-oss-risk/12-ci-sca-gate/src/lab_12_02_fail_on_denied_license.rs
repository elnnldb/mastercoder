//! Lab 12-02 — Fail on denied license
//!
//! **WHY:** Legal CI gate blocks denied SPDX ids the same way CRITICAL does.
//! **WORKED EXAMPLE:** Any SPDX in deny set → Fail.
//! **HARD MODE:** Wipe; rebuild ci_on_licenses.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

use crate::lab_12_01_fail_on_critical::CiResult;

pub fn ci_on_licenses(found: &[&str], deny: &[&str]) -> CiResult {
    if found.iter().any(|f| deny.contains(f)) {
        CiResult::Fail
    } else {
        CiResult::Pass
    }
}

pub fn ci_combined(critical: usize, found: &[&str], deny: &[&str]) -> CiResult {
    if critical > 0 || ci_on_licenses(found, deny) == CiResult::Fail {
        CiResult::Fail
    } else {
        CiResult::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denies_gpl_and_critical() {
        let deny = ["GPL-3.0-only"];
        assert_eq!(ci_on_licenses(&["MIT", "GPL-3.0-only"], &deny), CiResult::Fail);
        assert_eq!(ci_on_licenses(&["MIT"], &deny), CiResult::Pass);
        assert_eq!(ci_combined(1, &["MIT"], &deny), CiResult::Fail);
        assert_eq!(ci_combined(0, &["MIT"], &deny), CiResult::Pass);
    }
}
