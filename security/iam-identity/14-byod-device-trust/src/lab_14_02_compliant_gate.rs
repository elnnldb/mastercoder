//! Lab 14-02 — Compliant access gate
//!
//! **WHY:** Sensitive actions require full posture; fail closed on any false.
//! **WORKED EXAMPLE:** gate_device → Allow/Deny.
//! **HARD MODE:** Wipe; rebuild gate_device.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevicePosture {
    pub enrolled: bool,
    pub managed: bool,
    pub compliant: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny,
}

pub fn gate_device(p: &DevicePosture) -> Decision {
    if p.enrolled && p.managed && p.compliant {
        Decision::Allow
    } else {
        Decision::Deny
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denies_partial_posture() {
        assert_eq!(
            gate_device(&DevicePosture {
                enrolled: true,
                managed: false,
                compliant: true,
            }),
            Decision::Deny
        );
        assert_eq!(
            gate_device(&DevicePosture {
                enrolled: true,
                managed: true,
                compliant: true,
            }),
            Decision::Allow
        );
    }
}
