//! Lab 05-01 — Phishing→credential scenario narrative (no kits)
//!
//! **WHY:** Purple packs describe adversary story arcs for detection planning.
//! **WORKED EXAMPLE:** Stages with ATT&CK tags + detection opportunity labels.
//! **HARD MODE:** Wipe; rebuild ScenarioStage + pack completeness.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioStage {
    pub name: &'static str,
    pub technique_id: &'static str,
    pub detection_opportunity: &'static str,
}

/// Structured narrative only — not how to phish.
pub const PHISH_CRED_STAGES: &[ScenarioStage] = &[
    ScenarioStage {
        name: "lure_delivered",
        technique_id: "T1566",
        detection_opportunity: "mail_gateway_url_rewrite_anomaly",
    },
    ScenarioStage {
        name: "credential_submitted",
        technique_id: "T1078",
        detection_opportunity: "idp_login_from_new_asn",
    },
    ScenarioStage {
        name: "session_reuse",
        technique_id: "T1078",
        detection_opportunity: "impossible_travel_or_concurrent_session",
    },
    ScenarioStage {
        name: "lateral_attempt_labeled",
        technique_id: "T1021",
        detection_opportunity: "unusual_remote_service_auth",
    },
];

pub fn stage_by_name(name: &str) -> Option<&'static ScenarioStage> {
    PHISH_CRED_STAGES.iter().find(|s| s.name == name)
}

pub fn pack_complete(stages: &[ScenarioStage]) -> bool {
    stages.len() >= 3
        && stages.iter().all(|s| !s.detection_opportunity.is_empty())
        && stages.iter().all(|s| s.technique_id.starts_with('T'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrative_has_detections() {
        assert!(pack_complete(PHISH_CRED_STAGES));
        let s = stage_by_name("credential_submitted").unwrap();
        assert_eq!(s.technique_id, "T1078");
        assert!(!s.detection_opportunity.is_empty());
    }

    #[test]
    fn incomplete_pack_fails() {
        assert!(!pack_complete(&[]));
    }
}
