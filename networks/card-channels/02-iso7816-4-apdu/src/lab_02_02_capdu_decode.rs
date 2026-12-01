//! Lab 02-02 — CAPDU decode + bad Lc reject
//! Failure modes: truncated · bad-lc · trailing-junk · empty-header

use crate::lab_02_01_capdu_encode::{Capdu, Case, classify};

pub fn decode(bytes: &[u8]) -> Result<Capdu, &'static str> {
    if bytes.len() < 4 {
        return Err("truncated");
    }
    let cla = bytes[0];
    let ins = bytes[1];
    let p1 = bytes[2];
    let p2 = bytes[3];
    if bytes.len() == 4 {
        return Ok(Capdu { cla, ins, p1, p2, data: vec![], le: None });
    }
    if bytes.len() == 5 {
        return Ok(Capdu { cla, ins, p1, p2, data: vec![], le: Some(bytes[4]) });
    }
    // Case 3 or 4: Lc present
    let lc = bytes[4] as usize;
    if lc == 0 {
        return Err("bad-lc");
    }
    if bytes.len() < 5 + lc {
        return Err("bad-lc");
    }
    let data = bytes[5..5 + lc].to_vec();
    let rest = &bytes[5 + lc..];
    match rest.len() {
        0 => Ok(Capdu { cla, ins, p1, p2, data, le: None }),
        1 => Ok(Capdu { cla, ins, p1, p2, data, le: Some(rest[0]) }),
        _ => Err("trailing-junk"),
    }
}

pub fn decode_case(bytes: &[u8]) -> Result<Case, &'static str> {
    Ok(classify(&decode(bytes)?))
}

pub fn reject_empty_header(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.is_empty() {
        Err("empty-header")
    } else if bytes.len() < 4 {
        Err("truncated")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_cases() {
        let raw = [0x00, 0xA4, 0x04, 0x00, 0x02, 0xA0, 0x00, 0x00];
        let c = decode(&raw).unwrap();
        assert_eq!(c.data, vec![0xA0, 0x00]);
        assert_eq!(c.le, Some(0x00));
        assert_eq!(decode_case(&raw).unwrap(), Case::Case4);
    }

    #[test]
    fn bad_lc() {
        // Case 3/4 with Lc=0 is invalid (5-byte form is Case 2 Le=0, not Lc)
        assert_eq!(decode(&[0x00, 0xA4, 0x04, 0x00, 0x00, 0x00]), Err("bad-lc"));
        // Lc=3 but only 1 data byte
        assert_eq!(decode(&[0x00, 0xA4, 0x04, 0x00, 0x03, 0xAA]), Err("bad-lc"));
        assert_eq!(decode(&[0x00, 0xA4, 0x04, 0x00, 0x01, 0xAA, 0x00, 0xFF]), Err("trailing-junk"));
    }

    #[test]
    fn truncated() {
        assert_eq!(reject_empty_header(&[]), Err("empty-header"));
        assert_eq!(decode(&[0x00, 0xA4]), Err("truncated"));
        assert!(decode(&[0x80, 0xCA, 0x9F, 0x7F]).is_ok());
    }
}
