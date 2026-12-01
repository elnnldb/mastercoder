//! Lab 14-01 — Device posture flags
//!
//! **WHY:** BYOD access depends on explicit posture attributes from MDM.
//! **WORKED EXAMPLE:** DevicePosture struct + completeness.
//! **HARD MODE:** Wipe; rebuild DevicePosture.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevicePosture {
    pub enrolled: bool,
    pub managed: bool,
    pub compliant: bool,
}

pub fn posture_complete(p: &DevicePosture) -> bool {
    p.enrolled && p.managed && p.compliant
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_required() {
        assert!(posture_complete(&DevicePosture {
            enrolled: true,
            managed: true,
            compliant: true,
        }));
        assert!(!posture_complete(&DevicePosture {
            enrolled: true,
            managed: true,
            compliant: false,
        }));
    }
}
