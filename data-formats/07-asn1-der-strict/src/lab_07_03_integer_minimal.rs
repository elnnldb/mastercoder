//! Lab 07-03 — INTEGER minimal-octet form (DER)
//!
//! **WHY:** DER INTEGER must use the fewest octets that preserve two's-complement value (X.690).
//! **WORKED EXAMPLE:** `[0x00, 0x01]` rejected for value 1; `[0x01]` OK; `[0x00]` OK for zero.
//! **HARD MODE:** Rebuild minimal check from the “first 9 bits” rule.

use crate::lab_07_01_reject_indefinite::Asn1Error;

/// Return Ok(()) if `contents` is a DER-minimal INTEGER encoding.
pub fn integer_der_minimal(contents: &[u8]) -> Result<(), Asn1Error> {
    if contents.is_empty() {
        return Err(Asn1Error::UnsupportedLength);
    }
    if contents.len() == 1 {
        return Ok(());
    }
    // Unnecessary leading 0x00 when next high bit is 0
    if contents[0] == 0x00 && contents[1] & 0x80 == 0 {
        return Err(Asn1Error::NonMinimalInteger);
    }
    // Unnecessary leading 0xFF when next high bit is 1 (sign extension)
    if contents[0] == 0xFF && contents[1] & 0x80 != 0 {
        return Err(Asn1Error::NonMinimalInteger);
    }
    Ok(())
}

/// Parse INTEGER TLV and enforce DER minimal contents.
pub fn parse_der_integer(buf: &[u8]) -> Result<i64, Asn1Error> {
    let (tag, val, _) = crate::lab_07_01_reject_indefinite::parse_der_tlv(buf)?;
    if tag != 0x02 {
        return Err(Asn1Error::UnsupportedLength);
    }
    integer_der_minimal(val)?;
    // Teaching sketch: up to 8 content octets → i64
    if val.len() > 8 {
        return Err(Asn1Error::UnsupportedLength);
    }
    let mut acc: i64 = if val[0] & 0x80 != 0 { -1 } else { 0 };
    for &b in val {
        acc = (acc << 8) | (b as i64);
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_and_small() {
        integer_der_minimal(&[0x00]).unwrap();
        integer_der_minimal(&[0x01]).unwrap();
        integer_der_minimal(&[0x7F]).unwrap();
        integer_der_minimal(&[0x00, 0x80]).unwrap(); // 128 needs leading 0
        integer_der_minimal(&[0xFF, 0x7F]).unwrap(); // -129 needs leading FF
    }

    #[test]
    fn reject_padded_positive() {
        assert_eq!(
            integer_der_minimal(&[0x00, 0x01]),
            Err(Asn1Error::NonMinimalInteger)
        );
    }

    #[test]
    fn reject_padded_negative() {
        assert_eq!(
            integer_der_minimal(&[0xFF, 0x80]),
            Err(Asn1Error::NonMinimalInteger)
        );
    }

    #[test]
    fn parse_values() {
        assert_eq!(parse_der_integer(&[0x02, 0x01, 0x00]).unwrap(), 0);
        assert_eq!(parse_der_integer(&[0x02, 0x01, 0x05]).unwrap(), 5);
        assert_eq!(parse_der_integer(&[0x02, 0x01, 0xFB]).unwrap(), -5);
        assert!(parse_der_integer(&[0x02, 0x02, 0x00, 0x01]).is_err());
    }
}
