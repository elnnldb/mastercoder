//! Lab 02-01 — ice foundation
//!
//! **WHY:** ICE candidates share foundation + component identity.
//! **WORKED EXAMPLE:** Model foundation/component fields.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IceCandidate {
    pub foundation: String,
    pub component: u8, // 1 = RTP, 2 = RTCP
    pub priority: u32,
    pub ip: String,
    pub port: u16,
}

pub fn is_rtp_component(c: &IceCandidate) -> bool {
    c.component == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtp_component() {
        let c = IceCandidate {
            foundation: "udpcandidate1".into(),
            component: 1,
            priority: 100,
            ip: "1.2.3.4".into(),
            port: 9,
        };
        assert!(is_rtp_component(&c));
        assert!(!c.foundation.is_empty());
    }
}

