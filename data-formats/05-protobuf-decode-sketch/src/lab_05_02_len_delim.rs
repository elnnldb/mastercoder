//! Lab 05-02 — Decode length-delimited field
//!
//! **WHY:** Strings/bytes/embedded messages use length-delimited wire type.
//! **WORKED EXAMPLE:** field 2, "hi" round-trips.
//! **HARD MODE:** Rebuild message field decoder.

use crate::lab_05_01_varint::{encode_varint, decode_varint, PbError};

#[derive(Debug, PartialEq, Eq)]
pub enum FieldError { Truncated, BadWireType, Utf8 }

pub fn encode_string_field(field: u32, s: &str) -> Vec<u8> {
    let mut out = encode_varint(((field as u64) << 3) | 2);
    out.extend(encode_varint(s.len() as u64));
    out.extend_from_slice(s.as_bytes());
    out
}

pub fn decode_string_field(buf: &[u8]) -> Result<(u32, String, usize), FieldError> {
    let (key, n0) = decode_varint(buf).map_err(|_| FieldError::Truncated)?;
    let wt = key & 7;
    let field = (key >> 3) as u32;
    if wt != 2 { return Err(FieldError::BadWireType); }
    let (len, n1) = decode_varint(&buf[n0..]).map_err(|_| FieldError::Truncated)?;
    let start = n0 + n1;
    let end = start + len as usize;
    if buf.len() < end { return Err(FieldError::Truncated); }
    let s = std::str::from_utf8(&buf[start..end]).map_err(|_| FieldError::Utf8)?.to_string();
    Ok((field, s, end))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let enc = encode_string_field(2, "hi");
        let (f, s, used) = decode_string_field(&enc).unwrap();
        assert_eq!((f, s.as_str(), used), (2, "hi", enc.len()));
    }
}
