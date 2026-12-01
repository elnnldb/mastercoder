//! Lab 06-04 — Indefinite-length constructed walk
//!
//! **WHY:** BER allows length `0x80` for constructed; contents end at EOC `00 00` (X.690).
//! **WORKED EXAMPLE:** indefinite SEQUENCE of one INTEGER ends before trailing junk.
//! **HARD MODE:** Rebuild indefinite walker; never treat EOC as a value TLV.

use crate::lab_06_01_parse_tlv::{parse_tlv, Asn1Error, Tlv};

/// Walk children of an indefinite-length constructed TLV.
///
/// `buf` starts at the identifier octet. Length must be `0x80`.
/// Returns child TLVs and total bytes consumed including EOC.
pub fn walk_indefinite(buf: &[u8]) -> Result<(Vec<Tlv<'_>>, usize), Asn1Error> {
    if buf.len() < 2 {
        return Err(Asn1Error::Truncated);
    }
    let tag = buf[0];
    if tag & 0x20 == 0 {
        // Indefinite only legal for constructed
        return Err(Asn1Error::UnsupportedLength);
    }
    if buf[1] != 0x80 {
        return Err(Asn1Error::UnsupportedLength);
    }

    let mut offset = 2;
    let mut out = Vec::new();
    loop {
        if buf.len() < offset + 2 {
            return Err(Asn1Error::Truncated);
        }
        // End-of-contents: 00 00
        if buf[offset] == 0x00 && buf[offset + 1] == 0x00 {
            return Ok((out, offset + 2));
        }
        let (tlv, n) = parse_tlv(&buf[offset..])?;
        out.push(Tlv {
            tag: tlv.tag,
            value: tlv.value,
        });
        offset += n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indefinite_sequence_one_int() {
        // 30 80  02 01 01  00 00
        let buf = [0x30, 0x80, 0x02, 0x01, 0x01, 0x00, 0x00];
        let (kids, n) = walk_indefinite(&buf).unwrap();
        assert_eq!(kids.len(), 1);
        assert_eq!(kids[0].tag, 0x02);
        assert_eq!(kids[0].value, &[0x01]);
        assert_eq!(n, 7);
    }

    #[test]
    fn indefinite_two_children() {
        let buf = [
            0x30, 0x80, // SEQ indefinite
            0x02, 0x01, 0x0A, // INT 10
            0x04, 0x02, 0xDE, 0xAD, // OCTET STRING
            0x00, 0x00, // EOC
            0xFF, // trailing junk must not be consumed
        ];
        let (kids, n) = walk_indefinite(&buf).unwrap();
        assert_eq!(kids.len(), 2);
        assert_eq!(kids[1].value, &[0xDE, 0xAD]);
        assert_eq!(n, 11);
    }

    #[test]
    fn reject_primitive_indefinite() {
        let buf = [0x02, 0x80, 0x01, 0x00, 0x00];
        assert_eq!(walk_indefinite(&buf), Err(Asn1Error::UnsupportedLength));
    }

    #[test]
    fn reject_definite_outer() {
        let buf = [0x30, 0x03, 0x02, 0x01, 0x01];
        assert_eq!(walk_indefinite(&buf), Err(Asn1Error::UnsupportedLength));
    }
}
