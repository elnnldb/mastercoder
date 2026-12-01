//! Lab 05-02 — rtp ts ssrc
//!
//! **WHY:** RTP also carries timestamp and SSRC.
//! **WORKED EXAMPLE:** Complete header sketch fields.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_05_01_rtp_pt_seq::RtpHeaderLite;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RtpHeader {
    pub payload_type: u8,
    pub seq: u16,
    pub timestamp: u32,
    pub ssrc: u32,
}

pub fn extend(h: RtpHeaderLite, timestamp: u32, ssrc: u32) -> RtpHeader {
    RtpHeader {
        payload_type: h.payload_type,
        seq: h.seq,
        timestamp,
        ssrc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_05_01_rtp_pt_seq::parse_pt_seq;

    #[test]
    fn fields() {
        let h = extend(parse_pt_seq(96, 1), 90000, 0xabc);
        assert_eq!(h.timestamp, 90000);
        assert_eq!(h.ssrc, 0xabc);
    }
}

