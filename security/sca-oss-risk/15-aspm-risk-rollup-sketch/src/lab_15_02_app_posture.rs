//! Lab 15-02 — App posture
//!
//! **WHY:** ASPM presents an application risk posture from counts.
//! **WORKED EXAMPLE:** Critical>0 → CriticalRisk; else High>0 → Elevated; else Acceptable.
//! **HARD MODE:** Wipe; rebuild RiskPosture + posture_from.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

use crate::lab_15_01_severity_counts::SeverityCounts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskPosture {
    Acceptable,
    Elevated,
    CriticalRisk,
}

pub fn posture_from(c: &SeverityCounts) -> RiskPosture {
    if c.critical > 0 {
        RiskPosture::CriticalRisk
    } else if c.high > 0 {
        RiskPosture::Elevated
    } else {
        RiskPosture::Acceptable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_posture() {
        assert_eq!(
            posture_from(&SeverityCounts {
                critical: 1,
                ..Default::default()
            }),
            RiskPosture::CriticalRisk
        );
        assert_eq!(
            posture_from(&SeverityCounts {
                high: 2,
                ..Default::default()
            }),
            RiskPosture::Elevated
        );
        assert_eq!(
            posture_from(&SeverityCounts::default()),
            RiskPosture::Acceptable
        );
    }
}
