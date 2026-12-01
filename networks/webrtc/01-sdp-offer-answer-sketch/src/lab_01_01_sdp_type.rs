//! Lab 01-01 — sdp type
//!
//! **WHY:** JSEP session descriptions carry a type: offer/answer/pranswer/rollback.
//! **WORKED EXAMPLE:** Parse type field.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdpType {
    Offer,
    Answer,
    Pranswer,
    Rollback,
}

pub fn parse_sdp_type(s: &str) -> Option<SdpType> {
    match s {
        "offer" => Some(SdpType::Offer),
        "answer" => Some(SdpType::Answer),
        "pranswer" => Some(SdpType::Pranswer),
        "rollback" => Some(SdpType::Rollback),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types() {
        assert_eq!(parse_sdp_type("offer"), Some(SdpType::Offer));
        assert_eq!(parse_sdp_type("answer"), Some(SdpType::Answer));
        assert!(parse_sdp_type("nope").is_none());
    }
}

