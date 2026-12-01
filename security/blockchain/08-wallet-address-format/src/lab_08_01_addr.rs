//! Lab 08-01 — wallet address: version byte + payload + checksum
//!
//! **WHY:** Addresses encode network/version, payload, and a cheap checksum so
//! typos fail before funds move. Lab uses XOR/CRC-style checksum (not Base58Check).
//! **WORKED EXAMPLE:** version=1, payload=`dead` → encode with 2-byte checksum.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddrErr {
    EmptyPayload,
    PayloadTooLong(usize),
    BadVersion(u8),
}

const MAX_PAYLOAD: usize = 64;
const ALLOWED_VERSIONS: &[u8] = &[0x01, 0x02, 0x71]; // lab: main-sim / test / reg façade

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub version: u8,
    pub payload: Vec<u8>,
    pub checksum: u16,
}

/// CRC-ish / XOR-fold checksum over version || payload.
pub fn checksum16(version: u8, payload: &[u8]) -> u16 {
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

pub fn encode_address(version: u8, payload: &[u8]) -> Result<Address, AddrErr> {
    if payload.is_empty() {
        return Err(AddrErr::EmptyPayload);
    }
    if payload.len() > MAX_PAYLOAD {
        return Err(AddrErr::PayloadTooLong(payload.len()));
    }
    if !ALLOWED_VERSIONS.contains(&version) {
        return Err(AddrErr::BadVersion(version));
    }
    Ok(Address {
        version,
        payload: payload.to_vec(),
        checksum: checksum16(version, payload),
    })
}

pub fn address_bytes(addr: &Address) -> Vec<u8> {
    let mut out = Vec::with_capacity(1 + addr.payload.len() + 2);
    out.push(addr.version);
    out.extend_from_slice(&addr.payload);
    out.extend_from_slice(&addr.checksum.to_be_bytes());
    out
}

pub fn address_hex(addr: &Address) -> String {
    address_bytes(addr)
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_stable_checksum() {
        let a = encode_address(0x01, b"dead").unwrap();
        assert_eq!(a.checksum, checksum16(0x01, b"dead"));
        let hex = address_hex(&a);
        assert!(hex.starts_with("01"));
        assert_eq!(address_bytes(&a).len(), 1 + 4 + 2);
        let b = encode_address(0x01, b"dead").unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn rejects_bad_version_and_empty() {
        assert_eq!(encode_address(0x01, b""), Err(AddrErr::EmptyPayload));
        assert_eq!(encode_address(0xff, b"x"), Err(AddrErr::BadVersion(0xff)));
        let big = vec![0u8; MAX_PAYLOAD + 1];
        assert!(matches!(
            encode_address(0x02, &big),
            Err(AddrErr::PayloadTooLong(_))
        ));
        assert!(encode_address(0x71, b"reg").is_ok());
    }
}
