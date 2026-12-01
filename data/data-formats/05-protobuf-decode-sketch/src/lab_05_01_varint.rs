//! Lab 05-01 — Decode protobuf varint
//!
//! **WHY:** Varints encode integers densely; get edge cases right.
//! **WORKED EXAMPLE:** 300 → 0xAC 0x02.
//! **HARD MODE:** Rebuild encode + decode.

#[derive(Debug, PartialEq, Eq)]
pub enum PbError { Truncated, Overflow }

pub fn encode_varint(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 { b |= 0x80; out.push(b); } else { out.push(b); break; }
    }
    out
}

pub fn decode_varint(buf: &[u8]) -> Result<(u64, usize), PbError> {
    let mut result = 0u64;
    let mut shift = 0u32;
    for (i, b) in buf.iter().enumerate() {
        if shift >= 64 { return Err(PbError::Overflow); }
        result |= ((*b as u64) & 0x7f) << shift;
        if *b & 0x80 == 0 { return Ok((result, i + 1)); }
        shift += 7;
    }
    Err(PbError::Truncated)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_hundred() {
        assert_eq!(encode_varint(300), vec![0xAC, 0x02]);
        assert_eq!(decode_varint(&[0xAC, 0x02]).unwrap(), (300, 2));
    }
    #[test]
    fn zero() {
        assert_eq!(encode_varint(0), vec![0]);
        assert_eq!(decode_varint(&[0]).unwrap(), (0, 1));
    }
}
