//! Lab 08-02 — OPEN fields + KEEPALIVE
//!
//! **WHY:** OPEN carries version/AS/hold-time/BGP-ID; KEEPALIVE is header-only.
//! **WORKED EXAMPLE:** Parse OPEN body after common header.
//! **HARD MODE:** Wipe; rebuild OPEN parse.
//! DEFENSIVE — structure only; no live peering.

use crate::lab_08_01_marker_len_type::{
    encode_bgp_header, parse_bgp_header, TYPE_KEEPALIVE, TYPE_OPEN, BGP_HDR_LEN,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BgpOpen {
    pub version: u8,
    pub my_as: u16,
    pub hold_time: u16,
    pub bgp_id: [u8; 4],
}

pub fn parse_open_body(body: &[u8]) -> Option<BgpOpen> {
    if body.len() < 10 {
        return None;
    }
    let mut bgp_id = [0u8; 4];
    bgp_id.copy_from_slice(&body[5..9]);
    Some(BgpOpen {
        version: body[0],
        my_as: u16::from_be_bytes([body[1], body[2]]),
        hold_time: u16::from_be_bytes([body[3], body[4]]),
        bgp_id,
    })
}

pub fn encode_open_body(o: &BgpOpen) -> [u8; 10] {
    let mut b = [0u8; 10];
    b[0] = o.version;
    b[1..3].copy_from_slice(&o.my_as.to_be_bytes());
    b[3..5].copy_from_slice(&o.hold_time.to_be_bytes());
    b[5..9].copy_from_slice(&o.bgp_id);
    b[9] = 0; // opt param len = 0 sketch
    b
}

pub fn build_keepalive() -> [u8; BGP_HDR_LEN] {
    encode_bgp_header(19, TYPE_KEEPALIVE).unwrap()
}

pub fn build_open(o: &BgpOpen) -> Vec<u8> {
    let body = encode_open_body(o);
    let len = (BGP_HDR_LEN + body.len()) as u16;
    let mut v = encode_bgp_header(len, TYPE_OPEN).unwrap().to_vec();
    v.extend_from_slice(&body);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_roundtrip() {
        let o = BgpOpen {
            version: 4,
            my_as: 65001,
            hold_time: 90,
            bgp_id: [10, 0, 0, 1],
        };
        let msg = build_open(&o);
        let hdr = parse_bgp_header(&msg).unwrap();
        assert_eq!(hdr.typ, TYPE_OPEN);
        let body = parse_open_body(&msg[BGP_HDR_LEN..]).unwrap();
        assert_eq!(body, o);
    }

    #[test]
    fn keepalive_is_19() {
        let k = build_keepalive();
        assert_eq!(parse_bgp_header(&k).unwrap().length, 19);
    }
}
