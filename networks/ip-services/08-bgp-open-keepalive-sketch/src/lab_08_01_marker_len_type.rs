//! Lab 08-01 — BGP marker / length / type
//!
//! **WHY:** Every BGP message starts with 16-byte marker, 2-byte length, 1-byte type.
//! **WORKED EXAMPLE:** Parse common header; validate marker + length bounds.
//! **HARD MODE:** Wipe; rebuild header parse with fail-closed gates.
//! DEFENSIVE — no hijack labs.

pub const BGP_MARKER: [u8; 16] = [0xff; 16];
pub const BGP_HDR_LEN: usize = 19;
pub const BGP_MIN_LEN: u16 = 19;
pub const BGP_MAX_LEN: u16 = 4096;

pub const TYPE_OPEN: u8 = 1;
pub const TYPE_UPDATE: u8 = 2;
pub const TYPE_NOTIFICATION: u8 = 3;
pub const TYPE_KEEPALIVE: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BgpCommonHeader {
    pub length: u16,
    pub typ: u8,
}

pub fn parse_bgp_header(buf: &[u8]) -> Option<BgpCommonHeader> {
    if buf.len() < BGP_HDR_LEN {
        return None;
    }
    if buf[..16] != BGP_MARKER {
        return None;
    }
    let length = u16::from_be_bytes([buf[16], buf[17]]);
    if length < BGP_MIN_LEN || length > BGP_MAX_LEN {
        return None;
    }
    Some(BgpCommonHeader {
        length,
        typ: buf[18],
    })
}

pub fn encode_bgp_header(length: u16, typ: u8) -> Option<[u8; BGP_HDR_LEN]> {
    if length < BGP_MIN_LEN || length > BGP_MAX_LEN {
        return None;
    }
    let mut o = [0u8; BGP_HDR_LEN];
    o[..16].copy_from_slice(&BGP_MARKER);
    o[16..18].copy_from_slice(&length.to_be_bytes());
    o[18] = typ;
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keepalive_header() {
        let h = encode_bgp_header(19, TYPE_KEEPALIVE).unwrap();
        let p = parse_bgp_header(&h).unwrap();
        assert_eq!(p.typ, TYPE_KEEPALIVE);
        assert_eq!(p.length, 19);
    }

    #[test]
    fn bad_marker_fails() {
        let mut h = encode_bgp_header(19, TYPE_OPEN).unwrap();
        h[0] = 0x00;
        assert!(parse_bgp_header(&h).is_none());
    }

    #[test]
    fn oversize_len_fails() {
        assert!(encode_bgp_header(5000, TYPE_UPDATE).is_none());
    }
}
