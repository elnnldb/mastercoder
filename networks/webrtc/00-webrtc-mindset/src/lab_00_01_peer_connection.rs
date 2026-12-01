//! Lab 00-01 — peer connection
//!
//! **WHY:** WebRTC centers on an RTCPeerConnection lifecycle.
//! **WORKED EXAMPLE:** Model states New→Connecting→Connected→Closed.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcState {
    New,
    Connecting,
    Connected,
    Closed,
}

pub fn can_transition(from: PcState, to: PcState) -> bool {
    matches!(
        (from, to),
        (PcState::New, PcState::Connecting)
            | (PcState::Connecting, PcState::Connected)
            | (PcState::Connecting, PcState::Closed)
            | (PcState::Connected, PcState::Closed)
            | (PcState::New, PcState::Closed)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        assert!(can_transition(PcState::New, PcState::Connecting));
        assert!(can_transition(PcState::Connecting, PcState::Connected));
        assert!(can_transition(PcState::Connected, PcState::Closed));
    }

    #[test]
    fn illegal() {
        assert!(!can_transition(PcState::Closed, PcState::Connected));
        assert!(!can_transition(PcState::New, PcState::Connected));
    }
}

