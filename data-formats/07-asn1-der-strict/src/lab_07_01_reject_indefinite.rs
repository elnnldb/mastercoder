//! Lab 07-01 — Reject indefinite length (DER)
//!
//! **WHY:** DER forbids indefinite lengths; signed PKI structures must fail closed (X.690, RFC 5280).
//! **WORKED EXAMPLE:** SEQUENCE with length `0x80` → `Indefinite` error.
//! **HARD MODE:** Rebuild DER length/TLV gate.

#[derive(Debug, PartialEq, Eq)]
pub enum Asn1Error {
    Truncated,
    UnsupportedLength,
    Indefinite,
    NonMinimalInteger,
    UnsortedSetOf,
}

pub fn parse_length_der(buf: &[u8]) -> Result<(usize, usize), Asn1Error> {
    if buf.is_empty() {
        return Err(Asn1Error::Truncated);
    }
    let b0 = buf[0];
    if b0 == 0x80 {
        return Err(Asn1Error::Indefinite);
    }
    if b0 & 0x80 == 0 {
        return Ok((b0 as usize, 1));
    }
    let n = (b0 & 0x7f) as usize;
    if n == 0 || n > 4 || buf.len() < 1 + n {
        return Err(Asn1Error::UnsupportedLength);
    }
    let mut len = 0usize;
    for i in 0..n {
        len = (len << 8) | buf[1 + i] as usize;
    }
    Ok((len, 1 + n))
}

pub fn parse_der_tlv(buf: &[u8]) -> Result<(u8, &[u8], usize), Asn1Error> {
    if buf.is_empty() {
        return Err(Asn1Error::Truncated);
    }
    let tag = buf[0];
    let (len, ls) = parse_length_der(&buf[1..])?;
    let start = 1 + ls;
    let end = start + len;
    if buf.len() < end {
        return Err(Asn1Error::Truncated);
    }
    Ok((tag, &buf[start..end], end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_indefinite() {
        let buf = [0x30, 0x80, 0x02, 0x01, 0x01, 0x00, 0x00];
        assert_eq!(parse_der_tlv(&buf), Err(Asn1Error::Indefinite));
    }

    #[test]
    fn accept_definite() {
        let (tag, val, _) = parse_der_tlv(&[0x02, 0x01, 0x09]).unwrap();
        assert_eq!(tag, 0x02);
        assert_eq!(val, &[0x09]);
    }

    #[test]
    fn reject_bare_indefinite_length() {
        assert_eq!(parse_length_der(&[0x80]), Err(Asn1Error::Indefinite));
    }
}
