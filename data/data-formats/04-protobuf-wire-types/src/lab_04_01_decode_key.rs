//! Lab 04-01 — Decode field key / wire type
//!
//! **WHY:** Protobuf keys pack field number + wire type.
//! **WORKED EXAMPLE:** field 1 varint key byte 0x08 → (1, Varint).
//! **HARD MODE:** Rebuild key decode from varint.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireType { Varint = 0, Fixed64 = 1, LengthDelimited = 2, Fixed32 = 5 }

#[derive(Debug, PartialEq, Eq)]
pub enum PbError { Truncated, BadWireType(u64) }

pub fn decode_varint(buf: &[u8]) -> Result<(u64, usize), PbError> {
    let mut result = 0u64;
    let mut shift = 0u32;
    for (i, b) in buf.iter().enumerate() {
        if shift >= 64 { return Err(PbError::BadWireType(0)); }
        result |= ((*b as u64) & 0x7f) << shift;
        if *b & 0x80 == 0 { return Ok((result, i + 1)); }
        shift += 7;
    }
    Err(PbError::Truncated)
}

pub fn decode_key(buf: &[u8]) -> Result<(u32, WireType, usize), PbError> {
    let (key, n) = decode_varint(buf)?;
    let wt = key & 0x7;
    let field = (key >> 3) as u32;
    let wire = match wt {
        0 => WireType::Varint,
        1 => WireType::Fixed64,
        2 => WireType::LengthDelimited,
        5 => WireType::Fixed32,
        other => return Err(PbError::BadWireType(other)),
    };
    Ok((field, wire, n))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field1_varint() {
        let (f, w, n) = decode_key(&[0x08]).unwrap();
        assert_eq!((f, w, n), (1, WireType::Varint, 1));
    }
    #[test]
    fn field2_len() {
        let (f, w, _) = decode_key(&[0x12]).unwrap();
        assert_eq!((f, w), (2, WireType::LengthDelimited));
    }
}
