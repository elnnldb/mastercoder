//! Lab 06-01 — DHCPv6 msg-type + transaction-id
//!
//! **WHY:** First byte is msg-type; next 3 bytes are transaction-id.
//! **WORKED EXAMPLE:** Parse SOLICIT(1) / ADVERTISE(2) goldens.
//! **HARD MODE:** Wipe; rebuild 4-byte header parse.
//! DEFENSIVE — structure only.

pub const MSG_SOLICIT: u8 = 1;
pub const MSG_ADVERTISE: u8 = 2;
pub const MSG_REQUEST: u8 = 3;
pub const MSG_REPLY: u8 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dhcpv6Header {
    pub msg_type: u8,
    pub transaction_id: u32, // 24-bit
}

pub fn parse_dhcpv6_header(buf: &[u8]) -> Option<Dhcpv6Header> {
    if buf.len() < 4 {
        return None;
    }
    let tid = ((buf[1] as u32) << 16) | ((buf[2] as u32) << 8) | (buf[3] as u32);
    Some(Dhcpv6Header {
        msg_type: buf[0],
        transaction_id: tid,
    })
}

pub fn encode_dhcpv6_header(h: &Dhcpv6Header) -> [u8; 4] {
    [
        h.msg_type,
        ((h.transaction_id >> 16) & 0xff) as u8,
        ((h.transaction_id >> 8) & 0xff) as u8,
        (h.transaction_id & 0xff) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solicit_golden() {
        let h = Dhcpv6Header { msg_type: MSG_SOLICIT, transaction_id: 0xabcdef };
        let b = encode_dhcpv6_header(&h);
        let p = parse_dhcpv6_header(&b).unwrap();
        assert_eq!(p.msg_type, 1);
        assert_eq!(p.transaction_id, 0xabcdef);
    }

    #[test]
    fn advertise_type() {
        let b = [MSG_ADVERTISE, 0x01, 0x02, 0x03];
        assert_eq!(parse_dhcpv6_header(&b).unwrap().msg_type, 2);
    }

    #[test]
    fn short_fails() {
        assert!(parse_dhcpv6_header(&[1, 2, 3]).is_none());
    }
}
