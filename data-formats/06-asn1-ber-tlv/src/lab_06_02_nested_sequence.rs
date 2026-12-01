//! Lab 06-02 — Nested SEQUENCE walk
//!
//! **WHY:** SEQUENCE contents are concatenated TLVs.
//! **WORKED EXAMPLE:** SEQ { INT 1, INT 2 } walks two children.
//! **HARD MODE:** Rebuild walker.

use crate::lab_06_01_parse_tlv::{parse_tlv, Asn1Error, Tlv};

pub const TAG_SEQUENCE: u8 = 0x30;

pub fn walk_sequence(buf: &[u8]) -> Result<Vec<Tlv<'_>>, Asn1Error> {
    let (seq, _) = parse_tlv(buf)?;
    if seq.tag != TAG_SEQUENCE { return Err(Asn1Error::UnsupportedLength); }
    let mut rest = seq.value;
    let mut out = Vec::new();
    while !rest.is_empty() {
        let (tlv, n) = parse_tlv(rest)?;
        out.push(Tlv { tag: tlv.tag, value: tlv.value });
        rest = &rest[n..];
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_ints() {
        let buf = [0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x02];
        let kids = walk_sequence(&buf).unwrap();
        assert_eq!(kids.len(), 2);
        assert_eq!(kids[0].value, &[0x01]);
        assert_eq!(kids[1].value, &[0x02]);
    }
}
