//! Lab 09-02 — NLRI parse sketch
//!
//! **WHY:** Walk a sequence of length-prefixed prefixes fail-closed.
//! **WORKED EXAMPLE:** Parse multiple NLRIs from a golden buffer.
//! **HARD MODE:** Wipe; rebuild walk with remaining-byte checks.
//! DEFENSIVE — caps on prefix count.

use crate::lab_09_01_prefix_encode::prefix_octets;

pub const MAX_NLRI: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nlri {
    pub prefix_len: u8,
    pub prefix: Vec<u8>,
}

pub fn parse_nlri_list(buf: &[u8]) -> Option<Vec<Nlri>> {
    let mut i = 0;
    let mut out = Vec::new();
    while i < buf.len() {
        if out.len() >= MAX_NLRI {
            return None;
        }
        let plen = buf[i];
        i += 1;
        if plen > 32 {
            return None;
        }
        let n = prefix_octets(plen);
        if i + n > buf.len() {
            return None;
        }
        out.push(Nlri {
            prefix_len: plen,
            prefix: buf[i..i + n].to_vec(),
        });
        i += n;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_09_01_prefix_encode::encode_ipv4_prefix;

    #[test]
    fn two_prefixes() {
        let mut buf = encode_ipv4_prefix([192, 0, 2, 0], 24).unwrap();
        buf.extend(encode_ipv4_prefix([10, 0, 0, 0], 8).unwrap());
        let list = parse_nlri_list(&buf).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].prefix_len, 24);
        assert_eq!(list[1].prefix, vec![10]);
    }

    #[test]
    fn truncated_fails() {
        assert!(parse_nlri_list(&[24, 192, 0]).is_none());
    }
}
