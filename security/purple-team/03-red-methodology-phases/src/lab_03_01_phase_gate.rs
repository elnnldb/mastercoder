//! Lab 03-01 — Authorized red methodology phase gate
//!
//! **WHY:** PTES-like phases enforce process; this track never includes exploit code.
//! **WORKED EXAMPLE:** Cannot enter next phase until prior complete + still authorized.
//! **HARD MODE:** Wipe; rebuild phase gate.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RedPhase {
    PreEngagement = 0,
    IntelligenceGathering = 1,
    ThreatModeling = 2,
    VulnerabilityAnalysis = 3,
    Exploitation = 4, // labeled for methodology fidelity — NO exploit code in labs
    PostExploitation = 5,
    Reporting = 6,
}

#[derive(Debug, Clone)]
pub struct RedEngagement {
    pub authorized: bool,
    pub completed: Vec<RedPhase>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhaseError {
    NotAuthorized,
    PriorIncomplete,
}

pub fn can_enter(eng: &RedEngagement, target: RedPhase) -> Result<(), PhaseError> {
    if !eng.authorized {
        return Err(PhaseError::NotAuthorized);
    }
    let idx = target as usize;
    if idx == 0 {
        return Ok(());
    }
    let prior = match target {
        RedPhase::IntelligenceGathering => RedPhase::PreEngagement,
        RedPhase::ThreatModeling => RedPhase::IntelligenceGathering,
        RedPhase::VulnerabilityAnalysis => RedPhase::ThreatModeling,
        RedPhase::Exploitation => RedPhase::VulnerabilityAnalysis,
        RedPhase::PostExploitation => RedPhase::Exploitation,
        RedPhase::Reporting => RedPhase::PostExploitation,
        RedPhase::PreEngagement => unreachable!(),
    };
    if eng.completed.contains(&prior) {
        Ok(())
    } else {
        Err(PhaseError::PriorIncomplete)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pre_engagement_ok() {
        let e = RedEngagement { authorized: true, completed: vec![] };
        assert_eq!(can_enter(&e, RedPhase::PreEngagement), Ok(()));
    }

    #[test]
    fn blocks_unauthorized() {
        let e = RedEngagement { authorized: false, completed: vec![] };
        assert_eq!(can_enter(&e, RedPhase::PreEngagement), Err(PhaseError::NotAuthorized));
    }

    #[test]
    fn requires_prior() {
        let e = RedEngagement {
            authorized: true,
            completed: vec![RedPhase::PreEngagement],
        };
        assert_eq!(can_enter(&e, RedPhase::IntelligenceGathering), Ok(()));
        assert_eq!(
            can_enter(&e, RedPhase::ThreatModeling),
            Err(PhaseError::PriorIncomplete)
        );
    }
}
