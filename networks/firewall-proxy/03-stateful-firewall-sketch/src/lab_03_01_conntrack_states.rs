//! Lab 03-01 — Conntrack states NEW / ESTABLISHED / RELATED
//!
//! **WHY:** Stateful firewalls track flow lifecycle.
//! **WORKED EXAMPLE:** Classify packets by connection state.
//! **HARD MODE:** Wipe; rebuild `ConnState` + `next_state`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnState {
    New,
    Established,
    Related,
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketHint {
    Syn,
    AckData,
    RelatedChild,
    Unknown,
}

pub fn classify(hint: PacketHint) -> ConnState {
    match hint {
        PacketHint::Syn => ConnState::New,
        PacketHint::AckData => ConnState::Established,
        PacketHint::RelatedChild => ConnState::Related,
        PacketHint::Unknown => ConnState::Invalid,
    }
}

/// Simplified transition: New + AckData → Established.
pub fn next_state(current: ConnState, hint: PacketHint) -> ConnState {
    match (current, hint) {
        (ConnState::New, PacketHint::AckData) => ConnState::Established,
        (ConnState::Established, PacketHint::AckData) => ConnState::Established,
        (ConnState::Established, PacketHint::RelatedChild) => ConnState::Related,
        (ConnState::Invalid, PacketHint::Syn) => ConnState::New,
        (ConnState::Invalid, _) => ConnState::Invalid,
        (s, _) => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_hints() {
        assert_eq!(classify(PacketHint::Syn), ConnState::New);
        assert_eq!(classify(PacketHint::AckData), ConnState::Established);
        assert_eq!(classify(PacketHint::RelatedChild), ConnState::Related);
        assert_eq!(classify(PacketHint::Unknown), ConnState::Invalid);
    }

    #[test]
    fn new_to_established() {
        assert_eq!(
            next_state(ConnState::New, PacketHint::AckData),
            ConnState::Established
        );
    }
}
