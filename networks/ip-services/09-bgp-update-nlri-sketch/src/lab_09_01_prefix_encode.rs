//! Lab 09-01 — Prefix length encode
//!
//! **WHY:** NLRI is (prefix_len_bits, ceil(len/8) address octets).
//! **WORKED EXAMPLE:** Encode 192.0.2.0/24 and 10.0.0.0/8.
//! **HARD MODE:** Wipe; rebuild octet count + encode.
//! DEFENSIVE — structure only; no hijack.

pub fn prefix_octets(prefix_len_bits: u8) -> usize {
    ((prefix_len_bits as usize) + 7) / 8
}

pub fn encode_ipv4_prefix(addr: [u8; 4], prefix_len_bits: u8) -> Option<Vec<u8>> {
    if prefix_len_bits > 32 {
        return None;
    }
    let n = prefix_octets(prefix_len_bits);
    let mut v = Vec::with_capacity(1 + n);
    v.push(prefix_len_bits);
    v.extend_from_slice(&addr[..n]);
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slash24() {
        let b = encode_ipv4_prefix([192, 0, 2, 0], 24).unwrap();
        assert_eq!(b, vec![24, 192, 0, 2]);
        assert_eq!(prefix_octets(24), 3);
    }

    #[test]
    fn slash8() {
        assert_eq!(encode_ipv4_prefix([10, 0, 0, 0], 8).unwrap(), vec![8, 10]);
    }

    #[test]
    fn slash32() {
        assert_eq!(
            encode_ipv4_prefix([203, 0, 113, 1], 32).unwrap(),
            vec![32, 203, 0, 113, 1]
        );
    }

    #[test]
    fn bad_len() {
        assert!(encode_ipv4_prefix([1, 2, 3, 4], 33).is_none());
    }
}
