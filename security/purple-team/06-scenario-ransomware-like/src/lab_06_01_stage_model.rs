//! Lab 06-01 — Ransomware-like stage model (NO ransomware code)
//!
//! **WHY:** Defenders plan IR around labeled stages — not by writing encryptors.
//! **WORKED EXAMPLE:** Ordered stages with ATT&CK Impact tag where relevant.
//! **HARD MODE:** Wipe; rebuild stage order check.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RansomLikeStage {
    InitialAccess = 0,
    PrivilegeExpansion = 1,
    DataStaging = 2,
    ImpactEncryptionLabeled = 3, // label only — no encryption malware
    ExtortionNoticeLabeled = 4,  // label only
}

pub fn stage_label(s: RansomLikeStage) -> &'static str {
    match s {
        RansomLikeStage::InitialAccess => "initial_access",
        RansomLikeStage::PrivilegeExpansion => "privilege_expansion",
        RansomLikeStage::DataStaging => "data_staging",
        RansomLikeStage::ImpactEncryptionLabeled => "impact_encryption_labeled",
        RansomLikeStage::ExtortionNoticeLabeled => "extortion_notice_labeled",
    }
}

pub fn ordered(stages: &[RansomLikeStage]) -> bool {
    stages.windows(2).all(|w| w[0] < w[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_order() {
        let s = [
            RansomLikeStage::InitialAccess,
            RansomLikeStage::PrivilegeExpansion,
            RansomLikeStage::DataStaging,
            RansomLikeStage::ImpactEncryptionLabeled,
            RansomLikeStage::ExtortionNoticeLabeled,
        ];
        assert!(ordered(&s));
        assert_eq!(stage_label(RansomLikeStage::ImpactEncryptionLabeled), "impact_encryption_labeled");
    }

    #[test]
    fn out_of_order() {
        assert!(!ordered(&[
            RansomLikeStage::DataStaging,
            RansomLikeStage::InitialAccess
        ]));
    }
}
