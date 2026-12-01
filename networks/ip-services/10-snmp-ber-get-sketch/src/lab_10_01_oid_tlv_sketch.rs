//! Lab 10-01 — OID TLV sketch (ASN.1 light)
//!
//! **WHY:** OBJECT IDENTIFIER is BER tag 0x06 + length + base-128 arcs (sketch).
//! **WORKED EXAMPLE:** Encode/decode short OID arcs with definite short length.
//! **HARD MODE:** Wipe; rebuild TLV + arc pack sketch.
//! DEFENSIVE — structure only; no community brute.

pub const TAG_OID: u8 = 0x06;
pub const MAX_OID_LEN: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BerOid {
    pub arcs: Vec<u32>,
}

/// Pack first two arcs as 40*a0+a1, then base-128 for remaining (classic BER OID).
pub fn encode_oid_value(arcs: &[u32]) -> Option<Vec<u8>> {
    if arcs.len() < 2 || arcs[0] > 2 {
        return None;
    }
    let mut v = Vec::new();
    let first = arcs[0] * 40 + arcs[1];
    if first > 0xff {
        return None; // keep sketch simple
    }
    v.push(first as u8);
    for &arc in &arcs[2..] {
        // single-byte arcs only in this sketch (arc < 128)
        if arc >= 128 {
            return None;
        }
        v.push(arc as u8);
    }
    if v.len() > MAX_OID_LEN {
        return None;
    }
    Some(v)
}

pub fn encode_oid_tlv(arcs: &[u32]) -> Option<Vec<u8>> {
    let val = encode_oid_value(arcs)?;
    if val.len() > 127 {
        return None; // short-form length only
    }
    let mut out = Vec::with_capacity(2 + val.len());
    out.push(TAG_OID);
    out.push(val.len() as u8);
    out.extend_from_slice(&val);
    Some(out)
}

pub fn parse_oid_tlv(buf: &[u8]) -> Option<BerOid> {
    if buf.len() < 2 || buf[0] != TAG_OID {
        return None;
    }
    let len = buf[1] as usize;
    if len > MAX_OID_LEN || buf.len() < 2 + len || len == 0 {
        return None;
    }
    let val = &buf[2..2 + len];
    let first = val[0] as u32;
    let a0 = first / 40;
    let a1 = first % 40;
    let mut arcs = vec![a0, a1];
    for &b in &val[1..] {
        if b >= 128 {
            return None; // multi-byte not in this sketch
        }
        arcs.push(b as u32);
    }
    Some(BerOid { arcs })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sysdescr_like_oid() {
        // 1.3.6.1.2.1.1.1 sketch (sysDescr) — arcs small
        let arcs = [1, 3, 6, 1, 2, 1, 1, 1];
        let tlv = encode_oid_tlv(&arcs).unwrap();
        assert_eq!(tlv[0], TAG_OID);
        let p = parse_oid_tlv(&tlv).unwrap();
        assert_eq!(p.arcs, arcs);
    }

    #[test]
    fn bad_tag_fails() {
        assert!(parse_oid_tlv(&[0x04, 0x01, 0x00]).is_none());
    }
}
