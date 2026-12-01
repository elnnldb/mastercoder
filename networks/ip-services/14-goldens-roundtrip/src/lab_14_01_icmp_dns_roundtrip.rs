//! Lab 14-01 — ICMP/DNS encode→decode
//!
//! **WHY:** Roundtrip proves builders and parsers agree on golden bytes.
//! **WORKED EXAMPLE:** ICMP echo header + DNS header roundtrips.
//! **HARD MODE:** Wipe; rebuild both roundtrips.
//! DEFENSIVE — fidelity only.

pub fn icmp_encode(typ: u8, code: u8, id: u16, seq: u16) -> [u8; 8] {
    let mut o = [0u8; 8];
    o[0] = typ;
    o[1] = code;
    o[4..6].copy_from_slice(&id.to_be_bytes());
    o[6..8].copy_from_slice(&seq.to_be_bytes());
    o
}

pub fn icmp_decode(b: &[u8]) -> Option<(u8, u8, u16, u16)> {
    if b.len() < 8 {
        return None;
    }
    Some((
        b[0],
        b[1],
        u16::from_be_bytes([b[4], b[5]]),
        u16::from_be_bytes([b[6], b[7]]),
    ))
}

pub fn dns_hdr_encode(id: u16, flags: u16, qd: u16, an: u16) -> [u8; 12] {
    let mut o = [0u8; 12];
    o[0..2].copy_from_slice(&id.to_be_bytes());
    o[2..4].copy_from_slice(&flags.to_be_bytes());
    o[4..6].copy_from_slice(&qd.to_be_bytes());
    o[6..8].copy_from_slice(&an.to_be_bytes());
    o
}

pub fn dns_hdr_decode(b: &[u8]) -> Option<(u16, u16, u16, u16)> {
    if b.len() < 12 {
        return None;
    }
    Some((
        u16::from_be_bytes([b[0], b[1]]),
        u16::from_be_bytes([b[2], b[3]]),
        u16::from_be_bytes([b[4], b[5]]),
        u16::from_be_bytes([b[6], b[7]]),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icmp_roundtrip() {
        let b = icmp_encode(8, 0, 0x1234, 7);
        assert_eq!(icmp_decode(&b).unwrap(), (8, 0, 0x1234, 7));
    }

    #[test]
    fn dns_roundtrip() {
        let b = dns_hdr_encode(0xabcd, 0x0100, 1, 0);
        assert_eq!(dns_hdr_decode(&b).unwrap(), (0xabcd, 0x0100, 1, 0));
    }
}
