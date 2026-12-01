//! Lab 04-02 — Skip unknown field by wire type
//!
//! **WHY:** Forward compatibility requires skipping unknowns safely.
//! **WORKED EXAMPLE:** skip varint / length-delimited.
//! **HARD MODE:** Rebuild skipper; never over-read.

use crate::lab_04_01_decode_key::{decode_varint, WireType, PbError};

pub fn skip_value(buf: &[u8], wt: WireType) -> Result<usize, PbError> {
    match wt {
        WireType::Varint => decode_varint(buf).map(|(_, n)| n),
        WireType::Fixed64 => if buf.len() < 8 { Err(PbError::Truncated) } else { Ok(8) },
        WireType::Fixed32 => if buf.len() < 4 { Err(PbError::Truncated) } else { Ok(4) },
        WireType::LengthDelimited => {
            let (len, n) = decode_varint(buf)?;
            let total = n + len as usize;
            if buf.len() < total { Err(PbError::Truncated) } else { Ok(total) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skip_varint() {
        assert_eq!(skip_value(&[0x96, 0x01], WireType::Varint).unwrap(), 2);
    }
    #[test]
    fn skip_len() {
        assert_eq!(skip_value(&[0x03, b'a', b'a', b'a'], WireType::LengthDelimited).unwrap(), 4);
    }
}
