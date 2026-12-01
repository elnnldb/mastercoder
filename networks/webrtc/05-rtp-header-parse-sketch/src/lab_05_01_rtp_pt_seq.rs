//! Lab 05-01 — rtp pt seq
//!
//! **WHY:** RTP header carries payload type and sequence number.
//! **WORKED EXAMPLE:** Parse PT + seq from a sketch header.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RtpHeaderLite {
    pub payload_type: u8,
    pub seq: u16,
}

pub fn parse_pt_seq(pt: u8, seq: u16) -> RtpHeaderLite {
    RtpHeaderLite {
        payload_type: pt & 0x7f,
        seq,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_pt() {
        let h = parse_pt_seq(0xFF, 42);
        assert_eq!(h.payload_type, 0x7f);
        assert_eq!(h.seq, 42);
    }
}

