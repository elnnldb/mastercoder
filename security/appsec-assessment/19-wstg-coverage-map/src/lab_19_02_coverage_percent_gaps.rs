//! Lab 19-02 — Coverage % helper + gap list
//!
//! **WHY:** Program leads need a numeric coverage sketch and an explicit gap list — not fake 100%.
//! **WORKED EXAMPLE:** percent covered + names of uncovered WSTG areas.
//! **HARD MODE:** Wipe; rebuild coverage % + gap reporter.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use crate::lab_19_01_wstg_category_map::{wstg_coverage_map, CoverageLink, WstgCategory};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageReport {
    pub total_categories: usize,
    pub covered_categories: usize,
    /// Integer percent 0..=100 (floor).
    pub coverage_percent: u8,
    pub gaps: Vec<&'static str>,
}

pub fn coverage_percent(covered: usize, total: usize) -> u8 {
    if total == 0 {
        return 0;
    }
    ((covered * 100) / total) as u8
}

pub fn build_report(map: &[CoverageLink]) -> CoverageReport {
    let total = map.len();
    let covered = map.iter().filter(|l| l.covered).count();
    let gaps: Vec<&'static str> = map
        .iter()
        .filter(|l| !l.covered)
        .map(|l| l.wstg_label)
        .collect();
    CoverageReport {
        total_categories: total,
        covered_categories: covered,
        coverage_percent: coverage_percent(covered, total),
        gaps,
    }
}

pub fn default_report() -> CoverageReport {
    let map = wstg_coverage_map();
    build_report(&map)
}

/// Categories that are covered but call out as *partial* in comments / empty catalog links.
pub fn thin_coverage_labels(map: &[CoverageLink]) -> Vec<&'static str> {
    map.iter()
        .filter(|l| l.covered && l.catalog_ids.is_empty())
        .map(|l| l.wstg_label)
        .collect()
}

pub fn category_covered(cat: WstgCategory) -> bool {
    wstg_coverage_map()
        .into_iter()
        .find(|l| l.category == cat)
        .map(|l| l.covered)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_helper() {
        assert_eq!(coverage_percent(10, 11), 90);
        assert_eq!(coverage_percent(0, 0), 0);
        assert_eq!(coverage_percent(11, 11), 100);
    }

    #[test]
    fn default_report_has_error_handling_gap() {
        let r = default_report();
        assert_eq!(r.total_categories, 11);
        assert_eq!(r.covered_categories, 10);
        assert_eq!(r.coverage_percent, 90);
        assert!(r.gaps.contains(&"Error Handling"));
    }

    #[test]
    fn thin_includes_info_and_business() {
        let map = wstg_coverage_map();
        let thin = thin_coverage_labels(&map);
        assert!(thin.contains(&"Information Gathering"));
        assert!(thin.contains(&"Business Logic Testing"));
    }

    #[test]
    fn crypto_marked_covered() {
        assert!(category_covered(WstgCategory::Cryptography));
        assert!(!category_covered(WstgCategory::ErrorHandling));
    }
}
