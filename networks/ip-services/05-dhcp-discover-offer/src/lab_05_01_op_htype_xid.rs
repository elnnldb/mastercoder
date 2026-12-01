//! Lab 05-01 — op / htype / xid
//!
//! **WHY:** BOOTREQUEST/REPLY, hardware type, and xid identify the exchange.
//! **WORKED EXAMPLE:** Parse fixed header prefix from a synthetic DHCP buffer.
//! **HARD MODE:** Wipe; rebuild header parse.
//! DEFENSIVE — no rogue DHCP attack recipes.

pub const DHCP_FIXED_MIN: usize = 236; // through options magic offset
pub const DHCP_MAGIC: [u8; 4] = [0x63, 0x82, 0x53, 0x63];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DhcpFixedPrefix {
    pub op: u8,    // 1=BOOTREQUEST, 2=BOOTREPLY
    pub htype: u8, // 1=ethernet
    pub hlen: u8,
    pub hops: u8,
    pub xid: u32,
}

pub fn parse_dhcp_prefix(buf: &[u8]) -> Option<DhcpFixedPrefix> {
    if buf.len() < 8 {
        return None;
    }
    Some(DhcpFixedPrefix {
        op: buf[0],
        htype: buf[1],
        hlen: buf[2],
        hops: buf[3],
        xid: u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]),
    })
}

pub fn encode_prefix(p: &DhcpFixedPrefix) -> [u8; 8] {
    let mut o = [0u8; 8];
    o[0] = p.op;
    o[1] = p.htype;
    o[2] = p.hlen;
    o[3] = p.hops;
    o[4..8].copy_from_slice(&p.xid.to_be_bytes());
    o
}

pub fn is_bootrequest(p: &DhcpFixedPrefix) -> bool {
    p.op == 1
}

pub fn is_bootreply(p: &DhcpFixedPrefix) -> bool {
    p.op == 2
}

pub fn magic_cookie_ok(buf: &[u8]) -> bool {
    buf.len() >= 240 && buf[236..240] == DHCP_MAGIC
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discover_prefix() {
        let p = DhcpFixedPrefix { op: 1, htype: 1, hlen: 6, hops: 0, xid: 0xdeadbeef };
        let b = encode_prefix(&p);
        let q = parse_dhcp_prefix(&b).unwrap();
        assert!(is_bootrequest(&q));
        assert_eq!(q.xid, 0xdeadbeef);
    }

    #[test]
    fn offer_is_reply() {
        let p = DhcpFixedPrefix { op: 2, htype: 1, hlen: 6, hops: 0, xid: 1 };
        assert!(is_bootreply(&p));
    }

    #[test]
    fn magic_cookie() {
        let mut buf = vec![0u8; 240];
        buf[236..240].copy_from_slice(&DHCP_MAGIC);
        assert!(magic_cookie_ok(&buf));
        buf[236] = 0;
        assert!(!magic_cookie_ok(&buf));
    }
}
