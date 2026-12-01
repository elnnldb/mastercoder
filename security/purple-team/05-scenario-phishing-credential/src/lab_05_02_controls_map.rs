//! Lab 05-02 — Controls mapped to phishing→cred stages
//!
//! **WHY:** Every narrative stage should map to a preventive/detective control.
//! **WORKED EXAMPLE:** Control catalog keyed by stage name.
//! **HARD MODE:** Wipe; rebuild control lookup + coverage check.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_05_01_scenario_narrative::PHISH_CRED_STAGES;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Control {
    pub stage: &'static str,
    pub control: &'static str,
    pub kind: &'static str, // preventive | detective | corrective
}

pub const CONTROLS: &[Control] = &[
    Control { stage: "lure_delivered", control: "mail_security_gateway", kind: "preventive" },
    Control { stage: "lure_delivered", control: "user_phish_report_button", kind: "detective" },
    Control { stage: "credential_submitted", control: "mfa_required", kind: "preventive" },
    Control { stage: "session_reuse", control: "session_revoke_on_risk", kind: "corrective" },
    Control { stage: "lateral_attempt_labeled", control: "tiered_admin_segmentation", kind: "preventive" },
];

pub fn controls_for_stage(stage: &str) -> Vec<&'static Control> {
    CONTROLS.iter().filter(|c| c.stage == stage).collect()
}

pub fn every_stage_has_control() -> bool {
    PHISH_CRED_STAGES
        .iter()
        .all(|s| CONTROLS.iter().any(|c| c.stage == s.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage() {
        assert!(every_stage_has_control());
        assert!(!controls_for_stage("credential_submitted").is_empty());
        assert!(controls_for_stage("session_reuse")
            .iter()
            .any(|c| c.kind == "corrective"));
    }
}
