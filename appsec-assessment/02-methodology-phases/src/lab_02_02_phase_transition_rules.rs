//! Lab 02-02 — Phase transition rules
//!
//! **WHY:** Only forward methodology transitions are allowed (no skipping Report→Recon).
//! **WORKED EXAMPLE:** `can_transition` adjacency for PTES-like phases.
//! **HARD MODE:** Wipe; rebuild adjacency matrix.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use super::lab_02_01_phase_machine::Phase;

pub fn can_transition(from: Phase, to: Phase) -> bool {
    matches!(
        (from, to),
        (Phase::Scoping, Phase::ReconInventory)
            | (Phase::ReconInventory, Phase::VulnerabilityClassMapping)
            | (Phase::VulnerabilityClassMapping, Phase::ImpactRating)
            | (Phase::ImpactRating, Phase::Report)
            | (Phase::Report, Phase::Retest)
    )
}

pub fn next_phase(from: Phase) -> Option<Phase> {
    match from {
        Phase::Scoping => Some(Phase::ReconInventory),
        Phase::ReconInventory => Some(Phase::VulnerabilityClassMapping),
        Phase::VulnerabilityClassMapping => Some(Phase::ImpactRating),
        Phase::ImpactRating => Some(Phase::Report),
        Phase::Report => Some(Phase::Retest),
        Phase::Retest => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_ok() {
        assert!(can_transition(Phase::Scoping, Phase::ReconInventory));
        assert!(can_transition(Phase::Report, Phase::Retest));
    }

    #[test]
    fn skip_forbidden() {
        assert!(!can_transition(Phase::Scoping, Phase::Report));
        assert!(!can_transition(Phase::Retest, Phase::Scoping));
    }

    #[test]
    fn next_chain() {
        assert_eq!(next_phase(Phase::ImpactRating), Some(Phase::Report));
        assert_eq!(next_phase(Phase::Retest), None);
    }
}
