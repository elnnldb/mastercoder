//! Lab 16-01 — Versioned binary header
//!
//! **WHY:** Saves need a magic + version without serde.
//! **WORKED EXAMPLE:** Encode/decode fixed header.
//! **HARD MODE:** Wipe; rebuild header codec.

pub const MAGIC: &[u8; 4] = b"SAVE";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveHeader {
    pub version: u16,
    pub payload_len: u32,
}

pub fn encode_header(h: SaveHeader) -> [u8; 10] {
    let mut out = [0u8; 10];
    out[0..4].copy_from_slice(MAGIC);
    out[4..6].copy_from_slice(&h.version.to_le_bytes());
    out[6..10].copy_from_slice(&h.payload_len.to_le_bytes());
    out
}

pub fn decode_header(bytes: &[u8]) -> Result<SaveHeader, &'static str> {
    if bytes.len() < 10 {
        return Err("short header");
    }
    if &bytes[0..4] != MAGIC {
        return Err("bad magic");
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    let payload_len = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]);
    Ok(SaveHeader {
        version,
        payload_len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_header() {
        let h = SaveHeader {
            version: 2,
            payload_len: 42,
        };
        let enc = encode_header(h);
        assert_eq!(decode_header(&enc).unwrap(), h);
        assert!(decode_header(b"XXXX").is_err());
    }
}
