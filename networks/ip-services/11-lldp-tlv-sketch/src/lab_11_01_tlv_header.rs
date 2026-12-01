//! Lab 11-01 — LLDP TLV header
//!
//! **WHY:** 7-bit type + 9-bit length packed into 2 bytes.
//! **WORKED EXAMPLE:** Encode/decode Chassis ID (1) and End of LLDPDU (0).
//! **HARD MODE:** Wipe; rebuild bit packing.
//! DEFENSIVE — structure only.

pub const TLV_END: u8 = 0;
pub const TLV_CHASSIS_ID: u8 = 1;
pub const TLV_PORT_ID: u8 = 2;
pub const TLV_TTL: u8 = 3;
pub const MAX_TLV_LEN: usize = 511; // 9-bit

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LldpTlvHeader {
    pub typ: u8,
    pub length: u16,
}

pub fn encode_tlv_header(typ: u8, length: u16) -> Option<[u8; 2]> {
    if typ > 127 || length as usize > MAX_TLV_LEN {
        return None;
    }
    let word = ((typ as u16) << 9) | (length & 0x1ff);
    Some(word.to_be_bytes())
}

pub fn parse_tlv_header(buf: &[u8]) -> Option<LldpTlvHeader> {
    if buf.len() < 2 {
        return None;
    }
    let word = u16::from_be_bytes([buf[0], buf[1]]);
    Some(LldpTlvHeader {
        typ: ((word >> 9) & 0x7f) as u8,
        length: word & 0x1ff,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chassis_hdr() {
        let h = encode_tlv_header(TLV_CHASSIS_ID, 7).unwrap();
        let p = parse_tlv_header(&h).unwrap();
        assert_eq!(p.typ, 1);
        assert_eq!(p.length, 7);
    }

    #[test]
    fn end_tlv() {
        let h = encode_tlv_header(TLV_END, 0).unwrap();
        assert_eq!(parse_tlv_header(&h).unwrap().typ, 0);
    }

    #[test]
    fn oversize_fails() {
        assert!(encode_tlv_header(1, 512).is_none());
    }
}
