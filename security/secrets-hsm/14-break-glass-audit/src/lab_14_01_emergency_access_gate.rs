//! Lab 14-01 — Emergency access gate
//!
//! **WHY:** Break-glass must be explicit, dual-controlled, and time-bounded.
//! **WORKED EXAMPLE:** allow_break_glass requires ticket + approver + window.
//! **HARD MODE:** Wipe; rebuild gate from BreakGlassRequest alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreakGlassRequest {
    pub ticket_id: String,
    pub requester: String,
    pub approver: String,
    pub now: u64,
    pub window_start: u64,
    pub window_end: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreakGlassError {
    MissingTicket,
    MissingApprover,
    SelfApproval,
    OutsideWindow,
}

pub fn allow_break_glass(req: &BreakGlassRequest) -> Result<(), BreakGlassError> {
    if req.ticket_id.trim().is_empty() {
        return Err(BreakGlassError::MissingTicket);
    }
    if req.approver.trim().is_empty() {
        return Err(BreakGlassError::MissingApprover);
    }
    if req.approver == req.requester {
        return Err(BreakGlassError::SelfApproval);
    }
    if req.now < req.window_start || req.now >= req.window_end {
        return Err(BreakGlassError::OutsideWindow);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> BreakGlassRequest {
        BreakGlassRequest {
            ticket_id: "INC-1".into(),
            requester: "oncall".into(),
            approver: "sre-lead".into(),
            now: 50,
            window_start: 0,
            window_end: 100,
        }
    }

    #[test]
    fn allows_valid() {
        assert_eq!(allow_break_glass(&base()), Ok(()));
    }

    #[test]
    fn blocks_self_approval() {
        let mut r = base();
        r.approver = r.requester.clone();
        assert_eq!(allow_break_glass(&r), Err(BreakGlassError::SelfApproval));
    }
}
