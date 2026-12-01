//! Lab 12-01 — Fail on CRITICAL
//!
//! **WHY:** CI SCA gates must fail the build on CRITICAL severity.
//! **WORKED EXAMPLE:** critical_count > 0 → Fail.
//! **HARD MODE:** Wipe; rebuild CiResult + ci_on_critical.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CiResult {
    Pass,
    Fail,
}

pub fn ci_on_critical(critical_count: usize) -> CiResult {
    if critical_count > 0 {
        CiResult::Fail
    } else {
        CiResult::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fails_when_critical() {
        assert_eq!(ci_on_critical(0), CiResult::Pass);
        assert_eq!(ci_on_critical(2), CiResult::Fail);
    }
}
