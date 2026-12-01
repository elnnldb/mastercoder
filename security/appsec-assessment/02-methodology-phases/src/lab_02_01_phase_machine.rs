//! Lab 02-01 — Assessment phase state machine
//!
//! **WHY:** Methodology phases are a gated state machine, not ad-hoc tool hopping.
//! **WORKED EXAMPLE:** Scoping → Recon → VulnMapping → Impact → Report → Retest.
//! **HARD MODE:** Wipe; rebuild transitions from Phase enum alone.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Scoping,
    ReconInventory,
    VulnerabilityClassMapping,
    ImpactRating,
    Report,
    Retest,
}

#[derive(Debug, Clone)]
pub struct PhaseMachine {
    pub current: Phase,
    pub roe_ok: bool,
}

impl PhaseMachine {
    pub fn new(roe_ok: bool) -> Self {
        Self {
            current: Phase::Scoping,
            roe_ok,
        }
    }

    pub fn advance(&mut self) -> Result<Phase, &'static str> {
        if !self.roe_ok {
            return Err("RoE required before assessment phases");
        }
        self.current = match self.current {
            Phase::Scoping => Phase::ReconInventory,
            Phase::ReconInventory => Phase::VulnerabilityClassMapping,
            Phase::VulnerabilityClassMapping => Phase::ImpactRating,
            Phase::ImpactRating => Phase::Report,
            Phase::Report => Phase::Retest,
            Phase::Retest => return Err("already at final phase"),
        };
        Ok(self.current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_happy_path() {
        let mut m = PhaseMachine::new(true);
        assert_eq!(m.current, Phase::Scoping);
        assert_eq!(m.advance().unwrap(), Phase::ReconInventory);
        assert_eq!(m.advance().unwrap(), Phase::VulnerabilityClassMapping);
        assert_eq!(m.advance().unwrap(), Phase::ImpactRating);
        assert_eq!(m.advance().unwrap(), Phase::Report);
        assert_eq!(m.advance().unwrap(), Phase::Retest);
        assert!(m.advance().is_err());
    }

    #[test]
    fn blocks_without_roe() {
        let mut m = PhaseMachine::new(false);
        assert_eq!(m.advance(), Err("RoE required before assessment phases"));
    }
}
