//! Lab 02-01 — DNS ID and flags
//!
//! **WHY:** 16-bit ID + flags encode QR/OPCODE/AA/TC/RD/RA/RCODE.
//! **WORKED EXAMPLE:** Parse golden 12-byte header ID/flags.
//! **HARD MODE:** Wipe; rebuild flag extractors.
//! DEFENSIVE — no resolver abuse.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DnsFlags {
    pub qr: bool,
    pub opcode: u8,
    pub aa: bool,
    pub tc: bool,
    pub rd: bool,
    pub ra: bool,
    pub rcode: u8,
}

pub fn parse_flags(flags: u16) -> DnsFlags {
    DnsFlags {
        qr: (flags >> 15) & 1 == 1,
        opcode: ((flags >> 11) & 0xF) as u8,
        aa: (flags >> 10) & 1 == 1,
        tc: (flags >> 9) & 1 == 1,
        rd: (flags >> 8) & 1 == 1,
        ra: (flags >> 7) & 1 == 1,
        rcode: (flags & 0xF) as u8,
    }
}

pub fn parse_id_flags(hdr: &[u8]) -> Option<(u16, DnsFlags)> {
    if hdr.len() < 4 {
        return None;
    }
    let id = u16::from_be_bytes([hdr[0], hdr[1]]);
    let flags = u16::from_be_bytes([hdr[2], hdr[3]]);
    Some((id, parse_flags(flags)))
}

pub fn encode_flags(f: &DnsFlags) -> u16 {
    let mut v: u16 = 0;
    if f.qr { v |= 1 << 15; }
    v |= (f.opcode as u16 & 0xF) << 11;
    if f.aa { v |= 1 << 10; }
    if f.tc { v |= 1 << 9; }
    if f.rd { v |= 1 << 8; }
    if f.ra { v |= 1 << 7; }
    v |= f.rcode as u16 & 0xF;
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_noerror_golden() {
        let h = [0x12, 0x34, 0x81, 0x80];
        let (id, f) = parse_id_flags(&h).unwrap();
        assert_eq!(id, 0x1234);
        assert!(f.qr && f.rd && f.ra);
        assert_eq!(f.rcode, 0);
        assert_eq!(f.opcode, 0);
    }

    #[test]
    fn encode_roundtrip_flags() {
        let f = DnsFlags { qr: true, opcode: 0, aa: false, tc: false, rd: true, ra: true, rcode: 0 };
        assert_eq!(encode_flags(&f), 0x8180);
    }

    #[test]
    fn truncated_fails() {
        assert!(parse_id_flags(&[0x12, 0x34]).is_none());
    }
}
