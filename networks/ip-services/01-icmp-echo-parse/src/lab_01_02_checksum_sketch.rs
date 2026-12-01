//! Lab 01-02 — ICMP checksum sketch
//!
//! **WHY:** Internet checksum (ones' complement) covers the ICMP message.
//! **WORKED EXAMPLE:** Compute / verify checksum on a golden echo.
//! **HARD MODE:** Wipe; rebuild ones' complement sum.
//! DEFENSIVE — validation sketch; no flood recipes.

pub fn internet_checksum(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut i = 0;
    while i + 1 < data.len() {
        let word = u16::from_be_bytes([data[i], data[i + 1]]) as u32;
        sum = sum.wrapping_add(word);
        i += 2;
    }
    if i < data.len() {
        sum = sum.wrapping_add((data[i] as u32) << 8);
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

pub fn verify_icmp_checksum(mut msg: Vec<u8>) -> bool {
    if msg.len() < 4 {
        return false;
    }
    let stored = u16::from_be_bytes([msg[2], msg[3]]);
    msg[2] = 0;
    msg[3] = 0;
    internet_checksum(&msg) == stored
}

pub fn encode_echo_with_checksum(typ: u8, code: u8, id: u16, seq: u16, payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(8 + payload.len());
    v.push(typ);
    v.push(code);
    v.extend_from_slice(&[0, 0]);
    v.extend_from_slice(&id.to_be_bytes());
    v.extend_from_slice(&seq.to_be_bytes());
    v.extend_from_slice(payload);
    let c = internet_checksum(&v);
    v[2] = (c >> 8) as u8;
    v[3] = (c & 0xff) as u8;
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_checksum() {
        let msg = encode_echo_with_checksum(8, 0, 0x1234, 1, b"ping");
        assert!(verify_icmp_checksum(msg.clone()));
        assert_eq!(msg[0], 8);
    }

    #[test]
    fn bad_checksum_detected() {
        let mut msg = encode_echo_with_checksum(8, 0, 1, 1, b"x");
        msg[2] ^= 0xff;
        assert!(!verify_icmp_checksum(msg));
    }

    #[test]
    fn empty_payload_ok() {
        let msg = encode_echo_with_checksum(0, 0, 0, 0, &[]);
        assert!(verify_icmp_checksum(msg));
    }
}
