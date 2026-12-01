//! Lab 01-02 — sdp fields
//!
//! **WHY:** SessionDescription is type + sdp blob.
//! **WORKED EXAMPLE:** Validate non-empty fields.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_01_01_sdp_type::SdpType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionDescription {
    pub typ: SdpType,
    pub sdp: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdpError {
    EmptySdp,
}

pub fn validate_sd(sd: &SessionDescription) -> Result<(), SdpError> {
    if sd.sdp.trim().is_empty() {
        Err(SdpError::EmptySdp)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_sdp() {
        let ok = SessionDescription {
            typ: SdpType::Offer,
            sdp: "v=0\r\n".into(),
        };
        assert!(validate_sd(&ok).is_ok());
        let bad = SessionDescription {
            typ: SdpType::Answer,
            sdp: "  ".into(),
        };
        assert_eq!(validate_sd(&bad), Err(SdpError::EmptySdp));
    }
}

