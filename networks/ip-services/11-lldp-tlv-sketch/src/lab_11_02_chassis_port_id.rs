//! Lab 11-02 — Chassis / Port ID sketch
//!
//! **WHY:** Chassis/Port ID TLVs start with a subtype byte then ID value.
//! **WORKED EXAMPLE:** Build and parse chassis MAC subtype + port iface name.
//! **HARD MODE:** Wipe; rebuild TLV body parse.
//! DEFENSIVE — structure only.

use crate::lab_11_01_tlv_header::{
    encode_tlv_header, parse_tlv_header, TLV_CHASSIS_ID, TLV_END, TLV_PORT_ID,
};

pub const CHASSIS_SUBTYPE_MAC: u8 = 4;
pub const PORT_SUBTYPE_IFNAME: u8 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdTlv {
    pub typ: u8,
    pub subtype: u8,
    pub value: Vec<u8>,
}

pub fn encode_id_tlv(typ: u8, subtype: u8, value: &[u8]) -> Option<Vec<u8>> {
    let len = 1 + value.len();
    if len > 511 {
        return None;
    }
    let mut v = encode_tlv_header(typ, len as u16)?.to_vec();
    v.push(subtype);
    v.extend_from_slice(value);
    Some(v)
}

pub fn parse_id_tlv(buf: &[u8]) -> Option<(IdTlv, usize)> {
    let hdr = parse_tlv_header(buf)?;
    let total = 2 + hdr.length as usize;
    if buf.len() < total || hdr.length < 1 {
        return None;
    }
    Some((
        IdTlv {
            typ: hdr.typ,
            subtype: buf[2],
            value: buf[3..total].to_vec(),
        },
        total,
    ))
}

pub fn end_tlv() -> [u8; 2] {
    encode_tlv_header(TLV_END, 0).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chassis_mac() {
        let mac = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55];
        let b = encode_id_tlv(TLV_CHASSIS_ID, CHASSIS_SUBTYPE_MAC, &mac).unwrap();
        let (t, n) = parse_id_tlv(&b).unwrap();
        assert_eq!(n, b.len());
        assert_eq!(t.subtype, 4);
        assert_eq!(t.value, mac);
    }

    #[test]
    fn port_ifname() {
        let b = encode_id_tlv(TLV_PORT_ID, PORT_SUBTYPE_IFNAME, b"eth0").unwrap();
        let (t, _) = parse_id_tlv(&b).unwrap();
        assert_eq!(t.value, b"eth0");
        let _ = end_tlv();
    }
}
