//! Lab 14-02 — NTP/DHCP encode→decode
//!
//! **WHY:** Cross-protocol golden discipline — same encode→decode bar.
//! **WORKED EXAMPLE:** NTP LI/VN/mode byte + DHCP xid prefix roundtrip.
//! **HARD MODE:** Wipe; rebuild both.
//! DEFENSIVE — fidelity only; no amp.

pub fn ntp_first_byte(li: u8, vn: u8, mode: u8) -> u8 {
    ((li & 3) << 6) | ((vn & 7) << 3) | (mode & 7)
}

pub fn ntp_decode_first(b0: u8) -> (u8, u8, u8) {
    ((b0 >> 6) & 3, (b0 >> 3) & 7, b0 & 7)
}

pub fn dhcp_xid_encode(op: u8, htype: u8, xid: u32) -> [u8; 8] {
    let mut o = [0u8; 8];
    o[0] = op;
    o[1] = htype;
    o[2] = 6;
    o[4..8].copy_from_slice(&xid.to_be_bytes());
    o
}

pub fn dhcp_xid_decode(b: &[u8]) -> Option<(u8, u8, u32)> {
    if b.len() < 8 {
        return None;
    }
    Some((b[0], b[1], u32::from_be_bytes([b[4], b[5], b[6], b[7]])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ntp_roundtrip() {
        let b0 = ntp_first_byte(0, 4, 3);
        assert_eq!(ntp_decode_first(b0), (0, 4, 3));
        assert_eq!(b0, 0x23);
    }

    #[test]
    fn dhcp_roundtrip() {
        let b = dhcp_xid_encode(1, 1, 0xdeadbeef);
        assert_eq!(dhcp_xid_decode(&b).unwrap(), (1, 1, 0xdeadbeef));
    }
}
