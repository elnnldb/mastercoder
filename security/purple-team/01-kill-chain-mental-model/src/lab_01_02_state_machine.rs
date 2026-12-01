//! Lab 01-02 — Kill-chain as state machine
//!
//! **WHY:** Model adversary progress as transitions defenders can interrupt — taxonomy only.
//! **WORKED EXAMPLE:** Valid forward transitions; reject skips without interrupt exception.
//! **HARD MODE:** Wipe; rebuild `transition` with interrupt flag.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_01_01_phase_order::{next_phase, KillChainPhase};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillChainState {
    pub phase: KillChainPhase,
    pub interrupted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionError {
    Interrupted,
    InvalidSkip,
    AlreadyTerminal,
}

/// Advance one phase if not interrupted. Skipping ahead is invalid (taxonomy enforcement).
pub fn transition(state: &KillChainState, target: KillChainPhase) -> Result<KillChainState, TransitionError> {
    if state.interrupted {
        return Err(TransitionError::Interrupted);
    }
    match next_phase(state.phase) {
        None => Err(TransitionError::AlreadyTerminal),
        Some(n) if n == target => Ok(KillChainState {
            phase: target,
            interrupted: false,
        }),
        Some(_) => Err(TransitionError::InvalidSkip),
    }
}

pub fn interrupt(state: &KillChainState) -> KillChainState {
    KillChainState {
        phase: state.phase,
        interrupted: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_ok() {
        let s = KillChainState {
            phase: KillChainPhase::Delivery,
            interrupted: false,
        };
        let n = transition(&s, KillChainPhase::Exploitation).unwrap();
        assert_eq!(n.phase, KillChainPhase::Exploitation);
    }

    #[test]
    fn skip_rejected() {
        let s = KillChainState {
            phase: KillChainPhase::Delivery,
            interrupted: false,
        };
        assert_eq!(
            transition(&s, KillChainPhase::Installation),
            Err(TransitionError::InvalidSkip)
        );
    }

    #[test]
    fn interrupt_blocks() {
        let s = interrupt(&KillChainState {
            phase: KillChainPhase::Delivery,
            interrupted: false,
        });
        assert_eq!(
            transition(&s, KillChainPhase::Exploitation),
            Err(TransitionError::Interrupted)
        );
    }
}
