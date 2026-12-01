//! Lab 05-01 — Trust / untrust / DMZ zone matrix
//!
//! **WHY:** Zone pairs encode high-level segmentation policy.
//! **WORKED EXAMPLE:** Matrix of from→to verdicts.
//! **HARD MODE:** Wipe; rebuild `matrix_verdict`.
//! DEFENSIVE / AUTHORIZED LAB ONLY — PCI-style segmentation concepts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone {
    Trust,
    Untrust,
    Dmz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneVerdict {
    Allow,
    Deny,
}

pub fn matrix_verdict(from: Zone, to: Zone) -> ZoneVerdict {
    use Zone::*;
    use ZoneVerdict::*;
    match (from, to) {
        (Trust, Trust) => Allow,
        (Trust, Dmz) => Allow,
        (Trust, Untrust) => Allow,
        (Dmz, Trust) => Deny,
        (Dmz, Dmz) => Allow,
        (Dmz, Untrust) => Allow,
        (Untrust, Trust) => Deny,
        (Untrust, Dmz) => Allow,
        (Untrust, Untrust) => Deny,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untrust_cannot_reach_trust() {
        assert_eq!(
            matrix_verdict(Zone::Untrust, Zone::Trust),
            ZoneVerdict::Deny
        );
    }

    #[test]
    fn trust_can_reach_dmz() {
        assert_eq!(matrix_verdict(Zone::Trust, Zone::Dmz), ZoneVerdict::Allow);
    }

    #[test]
    fn untrust_to_dmz_allowed() {
        assert_eq!(
            matrix_verdict(Zone::Untrust, Zone::Dmz),
            ZoneVerdict::Allow
        );
    }
}
