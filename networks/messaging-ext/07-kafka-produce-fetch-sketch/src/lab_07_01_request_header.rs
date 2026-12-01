//! Lab 07-01 — Kafka request header sketch
//!
//! **WHY:** Kafka requests carry api_key, api_version, correlation_id (protocol guide).
//! **WORKED EXAMPLE:** Encode/decode big-endian header fields with size cap.
//! **HARD MODE:** Wipe; rebuild — wire shape only, not broker abuse.

pub const MAX_REQUEST: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestHeader {
    pub api_key: i16,
    pub api_version: i16,
    pub correlation_id: i32,
}

pub fn encode_header(h: &RequestHeader) -> [u8; 8] {
    let mut out = [0u8; 8];
    out[0..2].copy_from_slice(&h.api_key.to_be_bytes());
    out[2..4].copy_from_slice(&h.api_version.to_be_bytes());
    out[4..8].copy_from_slice(&h.correlation_id.to_be_bytes());
    out
}

pub fn parse_header(buf: &[u8]) -> Option<RequestHeader> {
    if buf.len() < 8 {
        return None;
    }
    Some(RequestHeader {
        api_key: i16::from_be_bytes(buf[0..2].try_into().ok()?),
        api_version: i16::from_be_bytes(buf[2..4].try_into().ok()?),
        correlation_id: i32::from_be_bytes(buf[4..8].try_into().ok()?),
    })
}

/// Produce=0, Fetch=1 in classic Kafka API keys.
pub fn is_produce(h: &RequestHeader) -> bool {
    h.api_key == 0
}

pub fn is_fetch(h: &RequestHeader) -> bool {
    h.api_key == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_produce() {
        let h = RequestHeader {
            api_key: 0,
            api_version: 3,
            correlation_id: 0x0A0B0C0D,
        };
        let b = encode_header(&h);
        assert_eq!(&b[0..2], &[0x00, 0x00]);
        assert_eq!(&b[4..8], &[0x0A, 0x0B, 0x0C, 0x0D]);
        assert_eq!(parse_header(&b), Some(h));
        assert!(is_produce(&h));
        assert!(!is_fetch(&h));
    }

    #[test]
    fn rejects_short() {
        assert!(parse_header(&[0u8; 7]).is_none());
        assert!(MAX_REQUEST >= 8);
    }
}
