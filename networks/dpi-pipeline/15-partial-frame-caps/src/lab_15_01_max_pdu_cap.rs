//! Lab 15-01 — Max PDU length gate
//!
//! **WHY:** Unbounded PDUs blow memory and reassembly state.
//! **WORKED EXAMPLE:** Accept only if len <= max_pdu.
//! **HARD MODE:** Wipe; rebuild `check_pdu_cap`.
//! AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PduDecision {
    Accept,
    RejectOversize,
}

pub fn check_pdu_cap(len: usize, max_pdu: usize) -> PduDecision {
    if len <= max_pdu {
        PduDecision::Accept
    } else {
        PduDecision::RejectOversize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap_boundary() {
        assert_eq!(check_pdu_cap(1500, 1500), PduDecision::Accept);
        assert_eq!(check_pdu_cap(1501, 1500), PduDecision::RejectOversize);
    }
}
