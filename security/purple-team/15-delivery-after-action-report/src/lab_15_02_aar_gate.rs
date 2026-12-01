//! Lab 15-02 — AAR completeness gate
//!
//! **WHY:** Fail closed if AAR lacks gaps, actions, or metrics after purple exercise.
//! **WORKED EXAMPLE:** Completeness gate before delivery.
//! **HARD MODE:** Wipe; rebuild `aar_deliverable`.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_15_01_aar_struct::AfterActionReport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AarError {
    MissingEngagement,
    NoDetectionsOrGapsNoted,
    NoActions,
    MissingMetrics,
}

pub fn aar_deliverable(aar: &AfterActionReport) -> Result<(), AarError> {
    if aar.engagement_id.is_empty() || aar.scenario.is_empty() {
        return Err(AarError::MissingEngagement);
    }
    if aar.detections_fired.is_empty() && aar.gaps.is_empty() {
        return Err(AarError::NoDetectionsOrGapsNoted);
    }
    if aar.actions.is_empty() {
        return Err(AarError::NoActions);
    }
    if aar.mttd_seconds.is_none() || aar.mttc_seconds.is_none() {
        return Err(AarError::MissingMetrics);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_15_01_aar_struct::ActionItem;

    fn good() -> AfterActionReport {
        AfterActionReport {
            engagement_id: "PT-2026-01".into(),
            scenario: "phish_cred".into(),
            detections_fired: vec!["DET-1".into()],
            gaps: vec!["gap".into()],
            actions: vec![ActionItem {
                title: "fix".into(),
                owner: "blue".into(),
                due: "2026-02-01".into(),
            }],
            mttd_seconds: Some(70),
            mttc_seconds: Some(90),
        }
    }

    #[test]
    fn deliverable() {
        assert_eq!(aar_deliverable(&good()), Ok(()));
    }

    #[test]
    fn blocks_incomplete() {
        let mut a = good();
        a.actions.clear();
        assert_eq!(aar_deliverable(&a), Err(AarError::NoActions));
        a = good();
        a.mttd_seconds = None;
        assert_eq!(aar_deliverable(&a), Err(AarError::MissingMetrics));
    }
}
