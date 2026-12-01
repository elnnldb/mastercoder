//! Lab 00-02 — fail closed gates
//!
//! **WHY:** Unknown or failing gates must block — fail closed.
//! **WORKED EXAMPLE:** GateResult::Unknown maps to Block.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateResult {
    Pass,
    Fail,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Block,
}

pub fn decide(gate: GateResult) -> Decision {
    match gate {
        GateResult::Pass => Decision::Allow,
        GateResult::Fail | GateResult::Unknown => Decision::Block,
    }
}

pub fn all_must_pass(gates: &[GateResult]) -> Decision {
    if gates.iter().all(|g| *g == GateResult::Pass) {
        Decision::Allow
    } else {
        Decision::Block
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_blocks() {
        assert_eq!(decide(GateResult::Unknown), Decision::Block);
        assert_eq!(decide(GateResult::Fail), Decision::Block);
        assert_eq!(decide(GateResult::Pass), Decision::Allow);
    }

    #[test]
    fn requires_every_gate_pass() {
        assert_eq!(all_must_pass(&[GateResult::Pass, GateResult::Pass]), Decision::Allow);
        assert_eq!(all_must_pass(&[GateResult::Pass, GateResult::Unknown]), Decision::Block);
    }
}

