//! Lab 01-01 — ICMP type/code parse
//!
//! **WHY:** Echo request/reply are identified by type (8/0) and code 0.
//! **WORKED EXAMPLE:** Parse 8-byte ICMP header prefix from golden bytes.
//! **HARD MODE:** Wipe; rebuild parse + classify.
//! DEFENSIVE — structure only; no amplification PoCs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IcmpHeader {
    pub typ: u8,
    pub code: u8,
    pub checksum: u16,
    pub identifier: u16,
    pub sequence: u16,
}

pub fn be16(b: &[u8]) -> Option<u16> {
    if b.len() < 2 {
        return None;
    }
    Some(u16::from_be_bytes([b[0], b[1]]))
}

/// Parse first 8 bytes of ICMP echo header. Fail-closed on short buffer.
pub fn parse_icmp_echo(buf: &[u8]) -> Option<IcmpHeader> {
    if buf.len() < 8 {
        return None;
    }
    Some(IcmpHeader {
        typ: buf[0],
        code: buf[1],
        checksum: be16(&buf[2..4])?,
        identifier: be16(&buf[4..6])?,
        sequence: be16(&buf[6..8])?,
    })
}

pub fn is_echo_request(h: &IcmpHeader) -> bool {
    h.typ == 8 && h.code == 0
}

pub fn is_echo_reply(h: &IcmpHeader) -> bool {
    h.typ == 0 && h.code == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_echo_request_golden() {
        let g = [0x08, 0x00, 0x00, 0x00, 0x12, 0x34, 0x00, 0x01];
        let h = parse_icmp_echo(&g).unwrap();
        assert!(is_echo_request(&h));
        assert!(!is_echo_reply(&h));
        assert_eq!(h.identifier, 0x1234);
        assert_eq!(h.sequence, 1);
    }

    #[test]
    fn parse_echo_reply_golden() {
        let g = [0x00, 0x00, 0xab, 0xcd, 0x12, 0x34, 0x00, 0x01];
        let h = parse_icmp_echo(&g).unwrap();
        assert!(is_echo_reply(&h));
        assert_eq!(h.checksum, 0xabcd);
    }

    #[test]
    fn truncated_fails_closed() {
        assert!(parse_icmp_echo(&[0x08, 0x00, 0x00]).is_none());
    }
}
