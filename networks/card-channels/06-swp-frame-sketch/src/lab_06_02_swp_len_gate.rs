//! Lab 06-02 — SWP bad-length gate
//! Failure modes: bad-length · oversize · truncated-header

use crate::lab_06_01_swp_headers::{SwpHeader, SwpFrameType, encode_swp, parse_swp_frame};

pub const MAX_PAYLOAD: u16 = 512;

pub fn validate_length_claim(claimed: u16, available_after_hdr: usize) -> Result<(), &'static str> {
    if claimed as usize > available_after_hdr {
        return Err("bad-length");
    }
    if claimed > MAX_PAYLOAD {
        return Err("oversize");
    }
    Ok(())
}

pub fn gate_frame(bytes: &[u8]) -> Result<SwpHeader, &'static str> {
    if bytes.len() < 4 {
        return Err("truncated-header");
    }
    let claimed = u16::from_be_bytes([bytes[2], bytes[3]]);
    validate_length_claim(claimed, bytes.len().saturating_sub(4))?;
    parse_swp_frame(bytes)
}

pub fn reject_bad_len_vector() -> Result<(), &'static str> {
    // Claim length 8 but only 2 payload bytes present
    let mut raw = encode_swp(SwpFrameType::Clt, 0x00, &[0xAA, 0xBB]).unwrap();
    raw[2] = 0x00;
    raw[3] = 0x08;
    match gate_frame(&raw) {
        Err("bad-length") => Ok(()),
        other => Err(match other {
            Ok(_) => "missed-bad-length",
            Err(e) => e,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversize_and_bad() {
        assert_eq!(validate_length_claim(10, 4), Err("bad-length"));
        assert_eq!(validate_length_claim(600, 600), Err("oversize"));
        assert!(validate_length_claim(4, 4).is_ok());
        assert!(reject_bad_len_vector().is_ok());
    }

    #[test]
    fn gate_ok() {
        let raw = encode_swp(SwpFrameType::Act, 0x00, &[1, 2, 3]).unwrap();
        let h = gate_frame(&raw).unwrap();
        assert_eq!(h.length, 3);
        assert_eq!(gate_frame(&[0x02]), Err("truncated-header"));
    }
}
