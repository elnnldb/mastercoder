//! Lab 15-01 — After-action report structure
//!
//! **WHY:** Purple delivery ends with lessons learned, gaps, and owners.
//! **WORKED EXAMPLE:** AAR fields for scenario, detections, gaps, actions.
//! **HARD MODE:** Wipe; rebuild AfterActionReport.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionItem {
    pub title: String,
    pub owner: String,
    pub due: String,
}

#[derive(Debug, Clone)]
pub struct AfterActionReport {
    pub engagement_id: String,
    pub scenario: String,
    pub detections_fired: Vec<String>,
    pub gaps: Vec<String>,
    pub actions: Vec<ActionItem>,
    pub mttd_seconds: Option<u64>,
    pub mttc_seconds: Option<u64>,
}

pub fn summary_line(aar: &AfterActionReport) -> String {
    format!(
        "{}|{}|detections={}|gaps={}|actions={}",
        aar.engagement_id,
        aar.scenario,
        aar.detections_fired.len(),
        aar.gaps.len(),
        aar.actions.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary() {
        let aar = AfterActionReport {
            engagement_id: "PT-2026-01".into(),
            scenario: "phish_cred".into(),
            detections_fired: vec!["DET-MFA-01".into()],
            gaps: vec!["no_asn_geo_rule".into()],
            actions: vec![ActionItem {
                title: "add geo rule".into(),
                owner: "blue".into(),
                due: "2026-02-01".into(),
            }],
            mttd_seconds: Some(70),
            mttc_seconds: Some(90),
        };
        assert!(summary_line(&aar).contains("detections=1"));
        assert!(summary_line(&aar).contains("actions=1"));
    }
}
