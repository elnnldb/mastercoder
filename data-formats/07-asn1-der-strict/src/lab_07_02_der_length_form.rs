//! Lab 07-02 — Enforce shortest DER length
//!
//! **WHY:** DER requires shortest length encoding.
//! **WORKED EXAMPLE:** long-form for len<128 rejected.
//! **HARD MODE:** Rebuild DER length validator.

use crate::lab_07_01_reject_indefinite::Asn1Error;

pub fn der_length_ok(len_octets: &[u8]) -> Result<usize, Asn1Error> {
    if len_octets.is_empty() { return Err(Asn1Error::Truncated); }
    let b0 = len_octets[0];
    if b0 & 0x80 == 0 { return Ok(b0 as usize); }
    if b0 == 0x80 { return Err(Asn1Error::Indefinite); }
    let n = (b0 & 0x7f) as usize;
    if n == 0 || n > 4 || len_octets.len() < 1 + n { return Err(Asn1Error::UnsupportedLength); }
    if len_octets[1] == 0 { return Err(Asn1Error::UnsupportedLength); }
    let mut len = 0usize;
    for i in 0..n { len = (len << 8) | len_octets[1 + i] as usize; }
    let min_bytes = match len {
        0..=0x7f => 0,
        0x80..=0xff => 1,
        0x100..=0xffff => 2,
        0x10000..=0xffffff => 3,
        _ => 4,
    };
    if n != min_bytes { return Err(Asn1Error::UnsupportedLength); }
    Ok(len)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_form() { assert_eq!(der_length_ok(&[0x05]).unwrap(), 5); }
    #[test]
    fn reject_non_shortest() { assert!(der_length_ok(&[0x81, 0x05]).is_err()); }
}
