//! Lab 01-02 — ATR reject gates
//! Failure modes: truncated-atr · bad-ts · empty-atr · overlong-claim

use crate::lab_01_01_atr_parse::parse_atr;

pub fn reject_empty(bytes: &[u8]) -> Result<&[u8], &'static str> {
    if bytes.is_empty() {
        Err("empty-atr")
    } else {
        Ok(bytes)
    }
}

pub fn validate_atr(bytes: &[u8]) -> Result<(), &'static str> {
    reject_empty(bytes)?;
    let _ = parse_atr(bytes)?;
    if bytes.len() > 33 {
        // ISO 7816-3 practical upper bound teaching clamp
        return Err("overlong-atr");
    }
    Ok(())
}

pub fn expect_protocol_hint(t0_y: u8, want_td: bool) -> Result<(), &'static str> {
    let has_td = (t0_y & 0x08) != 0;
    if want_td && !has_td {
        return Err("missing-td-hint");
    }
    if !want_td && has_td {
        return Err("unexpected-td");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_truncated() {
        assert_eq!(validate_atr(&[]), Err("empty-atr"));
        assert_eq!(validate_atr(&[0x3B]), Err("truncated-atr"));
        // claims K=5 but only 2 historical bytes present
        assert_eq!(validate_atr(&[0x3B, 0x05, 0x01, 0x02]), Err("truncated-atr"));
    }

    #[test]
    fn rejects_bad_ts() {
        assert_eq!(validate_atr(&[0x00, 0x00]), Err("bad-ts"));
        assert_eq!(validate_atr(&[0xFF, 0x00]), Err("bad-ts"));
    }

    #[test]
    fn accepts_valid() {
        assert!(validate_atr(&[0x3F, 0x00]).is_ok());
        assert!(validate_atr(&[0x3B, 0x02, 0xAA, 0xBB]).is_ok());
    }

    #[test]
    fn td_hint() {
        assert_eq!(expect_protocol_hint(0x00, true), Err("missing-td-hint"));
        assert!(expect_protocol_hint(0x08, true).is_ok());
        assert_eq!(expect_protocol_hint(0x08, false), Err("unexpected-td"));
    }
}
