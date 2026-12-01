//! Lab 06-02 — Nested SEQUENCE walk (definite)
//!
//! **WHY:** SEQUENCE contents are concatenated TLVs (X.690 constructed encoding).
//! **WORKED EXAMPLE:** `SEQ { INT 1, INT 2 }` → two child TLVs.
//! **HARD MODE:** Rebuild walker; reject non-SEQUENCE outer tag.

use crate::lab_06_01_parse_tlv::{parse_tlv, Asn1Error, Tlv};

pub const TAG_SEQUENCE: u8 = 0x30; // universal constructed, tag number 16

pub fn walk_sequence(buf: &[u8]) -> Result<Vec<Tlv<'_>>, Asn1Error> {
    let (seq, _) = parse_tlv(buf)?;
    if seq.tag != TAG_SEQUENCE {
        return Err(Asn1Error::UnsupportedLength);
    }
    let mut rest = seq.value;
    let mut out = Vec::new();
    while !rest.is_empty() {
        let (tlv, n) = parse_tlv(rest)?;
        out.push(Tlv {
            tag: tlv.tag,
            value: tlv.value,
        });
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

    #[test]
    fn nested_sequence() {
        // SEQ { SEQ { INT 7 }, INT 8 }
        let buf = [
            0x30, 0x08, // outer
            0x30, 0x03, 0x02, 0x01, 0x07, // inner SEQ
            0x02, 0x01, 0x08,
        ];
        let kids = walk_sequence(&buf).unwrap();
        assert_eq!(kids.len(), 2);
        assert_eq!(kids[0].tag, TAG_SEQUENCE);
        assert_eq!(kids[1].value, &[0x08]);

        let mut inner_buf = vec![TAG_SEQUENCE, kids[0].value.len() as u8];
        inner_buf.extend_from_slice(kids[0].value);
        let inner = walk_sequence(&inner_buf).unwrap();
        assert_eq!(inner.len(), 1);
        assert_eq!(inner[0].value, &[0x07]);
    }

    #[test]
    fn reject_non_sequence() {
        assert!(walk_sequence(&[0x02, 0x01, 0x01]).is_err());
    }
}
