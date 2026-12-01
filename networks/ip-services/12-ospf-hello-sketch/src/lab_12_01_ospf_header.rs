//! Lab 12-01 — OSPF packet header
//!
//! **WHY:** OSPFv2 header is 24 bytes: version/type/len/router-id/area-id/...
//! **WORKED EXAMPLE:** Parse version=2 type=Hello from golden.
//! **HARD MODE:** Wipe; rebuild header parse.
//! DEFENSIVE — structure only.

pub const OSPF_HDR_LEN: usize = 24;
pub const TYPE_HELLO: u8 = 1;
pub const TYPE_DBD: u8 = 2;
pub const TYPE_LSR: u8 = 3;
pub const TYPE_LSU: u8 = 4;
pub const TYPE_LSACK: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OspfHeader {
    pub version: u8,
    pub typ: u8,
    pub packet_length: u16,
    pub router_id: [u8; 4],
    pub area_id: [u8; 4],
}

pub fn parse_ospf_header(buf: &[u8]) -> Option<OspfHeader> {
    if buf.len() < OSPF_HDR_LEN {
        return None;
    }
    if buf[0] != 2 {
        return None; // OSPFv2 only in this sketch
    }
    let mut router_id = [0u8; 4];
    let mut area_id = [0u8; 4];
    router_id.copy_from_slice(&buf[4..8]);
    area_id.copy_from_slice(&buf[8..12]);
    Some(OspfHeader {
        version: buf[0],
        typ: buf[1],
        packet_length: u16::from_be_bytes([buf[2], buf[3]]),
        router_id,
        area_id,
    })
}

pub fn encode_ospf_header(h: &OspfHeader) -> [u8; OSPF_HDR_LEN] {
    let mut o = [0u8; OSPF_HDR_LEN];
    o[0] = h.version;
    o[1] = h.typ;
    o[2..4].copy_from_slice(&h.packet_length.to_be_bytes());
    o[4..8].copy_from_slice(&h.router_id);
    o[8..12].copy_from_slice(&h.area_id);
    // checksum/au_type/auth left zero in sketch
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_header() {
        let h = OspfHeader {
            version: 2,
            typ: TYPE_HELLO,
            packet_length: 44,
            router_id: [1, 1, 1, 1],
            area_id: [0, 0, 0, 0],
        };
        let b = encode_ospf_header(&h);
        assert_eq!(parse_ospf_header(&b).unwrap(), h);
    }

    #[test]
    fn bad_version_fails() {
        let mut b = encode_ospf_header(&OspfHeader {
            version: 2,
            typ: TYPE_HELLO,
            packet_length: 24,
            router_id: [0; 4],
            area_id: [0; 4],
        });
        b[0] = 3;
        assert!(parse_ospf_header(&b).is_none());
    }
}
