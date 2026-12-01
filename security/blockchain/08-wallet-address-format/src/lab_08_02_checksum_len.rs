//! Lab 08-02 — reject bad checksum and length
//!
//! **WHY:** Decode must enforce total length and recompute checksum. A flipped
//! nibble must fail before any wallet UI treats the string as valid.
//! **WORKED EXAMPLE:** valid bytes decode Ok; last checksum byte XOR 1 → BadChecksum.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeErr {
    TooShort { len: usize },
    TooLong { len: usize },
    BadChecksum { expected: u16, got: u16 },
    BadVersion(u8),
}

const MIN_LEN: usize = 1 + 1 + 2; // version + ≥1 payload + checksum
const MAX_LEN: usize = 1 + 64 + 2;
const ALLOWED_VERSIONS: &[u8] = &[0x01, 0x02, 0x71];

fn checksum16(version: u8, payload: &[u8]) -> u16 {
    let mut crc: u16 = 0xffff;
    crc ^= u16::from(version) << 8;
    for &b in payload {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedAddr {
    pub version: u8,
    pub payload: Vec<u8>,
}

pub fn decode_address(bytes: &[u8]) -> Result<DecodedAddr, DecodeErr> {
    let len = bytes.len();
    if len < MIN_LEN {
        return Err(DecodeErr::TooShort { len });
    }
    if len > MAX_LEN {
        return Err(DecodeErr::TooLong { len });
    }
    let version = bytes[0];
    if !ALLOWED_VERSIONS.contains(&version) {
        return Err(DecodeErr::BadVersion(version));
    }
    let payload = &bytes[1..len - 2];
    let got = u16::from_be_bytes([bytes[len - 2], bytes[len - 1]]);
    let expected = checksum16(version, payload);
    if got != expected {
        return Err(DecodeErr::BadChecksum { expected, got });
    }
    Ok(DecodedAddr {
        version,
        payload: payload.to_vec(),
    })
}

pub fn checksum_len_ok(bytes: &[u8]) -> Result<(), DecodeErr> {
    decode_address(bytes).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(version: u8, payload: &[u8]) -> Vec<u8> {
        let cs = checksum16(version, payload);
        let mut v = Vec::new();
        v.push(version);
        v.extend_from_slice(payload);
        v.extend_from_slice(&cs.to_be_bytes());
        v
    }

    #[test]
    fn roundtrip_and_length_gates() {
        let raw = encode(0x01, b"wallet");
        let d = decode_address(&raw).unwrap();
        assert_eq!(d.payload, b"wallet");
        checksum_len_ok(&raw).unwrap();
        assert_eq!(
            decode_address(&[0x01]),
            Err(DecodeErr::TooShort { len: 1 })
        );
        let huge = vec![0x01; MAX_LEN + 1];
        assert!(matches!(
            decode_address(&huge),
            Err(DecodeErr::TooLong { .. })
        ));
    }

    #[test]
    fn bad_checksum_and_version() {
        let mut raw = encode(0x02, b"abc");
        let last = raw.len() - 1;
        raw[last] ^= 0x01;
        assert!(matches!(
            decode_address(&raw),
            Err(DecodeErr::BadChecksum { .. })
        ));
        let mut bad_ver = encode(0x01, b"x");
        bad_ver[0] = 0xaa;
        // checksum won't match either, but version checked first
        assert_eq!(decode_address(&bad_ver), Err(DecodeErr::BadVersion(0xaa)));
    }
}
