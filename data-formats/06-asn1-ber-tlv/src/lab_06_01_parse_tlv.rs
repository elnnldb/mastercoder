//! Lab 06-01 — Parse BER TLV
//!
//! **WHY:** ASN.1 BER is tag-length-value everywhere in PKI/telecom.
//! **WORKED EXAMPLE:** INTEGER 02 01 05 → tag 2, value [5].
//! **HARD MODE:** Rebuild TLV parser (definite form).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tlv<'a> { pub tag: u8, pub value: &'a [u8] }

#[derive(Debug, PartialEq, Eq)]
pub enum Asn1Error { Truncated, UnsupportedLength, Indefinite }

pub fn parse_tlv(buf: &[u8]) -> Result<(Tlv<'_>, usize), Asn1Error> {
    if buf.len() < 2 { return Err(Asn1Error::Truncated); }
    let tag = buf[0];
    let (len, len_size) = parse_length(&buf[1..])?;
    let start = 1 + len_size;
    let end = start + len;
    if buf.len() < end { return Err(Asn1Error::Truncated); }
    Ok((Tlv { tag, value: &buf[start..end] }, end))
}

pub fn parse_length(buf: &[u8]) -> Result<(usize, usize), Asn1Error> {
    if buf.is_empty() { return Err(Asn1Error::Truncated); }
    let b0 = buf[0];
    if b0 & 0x80 == 0 { return Ok((b0 as usize, 1)); }
    if b0 == 0x80 { return Err(Asn1Error::Indefinite); }
    let n = (b0 & 0x7f) as usize;
    if n == 0 || n > 4 || buf.len() < 1 + n { return Err(Asn1Error::UnsupportedLength); }
    let mut len = 0usize;
    for i in 0..n { len = (len << 8) | buf[1 + i] as usize; }
    Ok((len, 1 + n))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integer() {
        let (tlv, n) = parse_tlv(&[0x02, 0x01, 0x05]).unwrap();
        assert_eq!(tlv.tag, 0x02);
        assert_eq!(tlv.value, &[0x05]);
        assert_eq!(n, 3);
    }
}
