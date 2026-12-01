//! Lab 07-04 — SET OF sorted-by-encoding check (DER)
//!
//! **WHY:** DER SET OF requires component encodings sorted as octet strings (X.690).
//! **WORKED EXAMPLE:** encodings `[02 01 01]` then `[02 01 02]` OK; reverse → UnsortedSetOf.
//! **HARD MODE:** Rebuild sort check; compare full DER encodings, not tag alone.

use crate::lab_07_01_reject_indefinite::{parse_der_tlv, Asn1Error};

const TAG_SET: u8 = 0x31;

/// Walk a definite SET / SET OF and ensure consecutive child encodings are non-decreasing.
pub fn set_of_der_sorted(buf: &[u8]) -> Result<Vec<&[u8]>, Asn1Error> {
    let (tag, value, _) = parse_der_tlv(buf)?;
    if tag != TAG_SET {
        return Err(Asn1Error::UnsupportedLength);
    }
    let mut rest = value;
    let mut encodings: Vec<&[u8]> = Vec::new();
    while !rest.is_empty() {
        let (_, _, n) = parse_der_tlv(rest)?;
        encodings.push(&rest[..n]);
        rest = &rest[n..];
    }
    for w in encodings.windows(2) {
        if w[0] > w[1] {
            return Err(Asn1Error::UnsortedSetOf);
        }
    }
    Ok(encodings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorted_two_ints() {
        // SET { INT 1, INT 2 } — encodings already in DER sort order
        let buf = [0x31, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x02];
        let enc = set_of_der_sorted(&buf).unwrap();
        assert_eq!(enc.len(), 2);
    }

    #[test]
    fn reject_unsorted() {
        // INT 2 then INT 1 — descending encodings
        let buf = [0x31, 0x06, 0x02, 0x01, 0x02, 0x02, 0x01, 0x01];
        assert_eq!(set_of_der_sorted(&buf), Err(Asn1Error::UnsortedSetOf));
    }

    #[test]
    fn empty_set_ok() {
        let buf = [0x31, 0x00];
        assert!(set_of_der_sorted(&buf).unwrap().is_empty());
    }

    #[test]
    fn reject_non_set() {
        assert!(set_of_der_sorted(&[0x30, 0x00]).is_err());
    }
}
