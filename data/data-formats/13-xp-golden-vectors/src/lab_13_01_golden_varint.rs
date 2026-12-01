//! Lab 13-01 — Golden varint vectors
//!
//! **WHY:** Golden vectors lock wire compatibility across refactors.
//! **WORKED EXAMPLE:** known encode/decode pairs.
//! **HARD MODE:** Rebuild codec; keep vectors green.

pub fn encode_varint(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut b = (v & 0x7f) as u8; v >>= 7;
        if v != 0 { b |= 0x80; out.push(b); } else { out.push(b); break; }
    }
    out
}

pub fn decode_varint(buf: &[u8]) -> Option<(u64, usize)> {
    let mut result = 0u64; let mut shift = 0u32;
    for (i, b) in buf.iter().enumerate() {
        result |= ((*b as u64) & 0x7f) << shift;
        if *b & 0x80 == 0 { return Some((result, i + 1)); }
        shift += 7;
        if shift >= 64 { return None; }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn golden() {
        let vectors: &[(u64, &[u8])] = &[
            (0, &[0x00]),
            (1, &[0x01]),
            (127, &[0x7f]),
            (128, &[0x80, 0x01]),
            (300, &[0xac, 0x02]),
        ];
        for &(v, bytes) in vectors {
            assert_eq!(encode_varint(v), bytes);
            assert_eq!(decode_varint(bytes).unwrap(), (v, bytes.len()));
        }
    }
}
