//! Lab 02-02 — QDCOUNT / ANCOUNT
//!
//! **WHY:** Section counts sit at offsets 4..12 of the DNS header.
//! **WORKED EXAMPLE:** Parse full 12-byte header counts from goldens.
//! **HARD MODE:** Wipe; rebuild header encode/decode.
//! DEFENSIVE — counts only; caps come in module 13.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DnsHeader {
    pub id: u16,
    pub flags: u16,
    pub qdcount: u16,
    pub ancount: u16,
    pub nscount: u16,
    pub arcount: u16,
}

pub fn parse_dns_header(buf: &[u8]) -> Option<DnsHeader> {
    if buf.len() < 12 {
        return None;
    }
    Some(DnsHeader {
        id: u16::from_be_bytes([buf[0], buf[1]]),
        flags: u16::from_be_bytes([buf[2], buf[3]]),
        qdcount: u16::from_be_bytes([buf[4], buf[5]]),
        ancount: u16::from_be_bytes([buf[6], buf[7]]),
        nscount: u16::from_be_bytes([buf[8], buf[9]]),
        arcount: u16::from_be_bytes([buf[10], buf[11]]),
    })
}

pub fn encode_dns_header(h: &DnsHeader) -> [u8; 12] {
    let mut o = [0u8; 12];
    o[0..2].copy_from_slice(&h.id.to_be_bytes());
    o[2..4].copy_from_slice(&h.flags.to_be_bytes());
    o[4..6].copy_from_slice(&h.qdcount.to_be_bytes());
    o[6..8].copy_from_slice(&h.ancount.to_be_bytes());
    o[8..10].copy_from_slice(&h.nscount.to_be_bytes());
    o[10..12].copy_from_slice(&h.arcount.to_be_bytes());
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_counts_golden() {
        let g = [
            0x12, 0x34, 0x81, 0x80,
            0x00, 0x01,
            0x00, 0x01,
            0x00, 0x00,
            0x00, 0x00,
        ];
        let h = parse_dns_header(&g).unwrap();
        assert_eq!(h.qdcount, 1);
        assert_eq!(h.ancount, 1);
        assert_eq!(h.nscount, 0);
    }

    #[test]
    fn encode_roundtrip() {
        let h = DnsHeader {
            id: 0xabcd,
            flags: 0x0100,
            qdcount: 1,
            ancount: 0,
            nscount: 0,
            arcount: 0,
        };
        let b = encode_dns_header(&h);
        assert_eq!(parse_dns_header(&b).unwrap(), h);
    }

    #[test]
    fn short_header_none() {
        assert!(parse_dns_header(&[0u8; 11]).is_none());
    }
}
