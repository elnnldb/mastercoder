//! Lab 06-02 — DHCPv6 option TLV sketch
//!
//! **WHY:** Options are 16-bit code + 16-bit length + value.
//! **WORKED EXAMPLE:** Parse CLIENTID (1) from a synthetic stream.
//! **HARD MODE:** Wipe; rebuild TLV with length caps.
//! DEFENSIVE — fail-closed on oversize.

pub const OPT_CLIENTID: u16 = 1;
pub const OPT_SERVERID: u16 = 2;
pub const OPT_IA_NA: u16 = 3;
pub const MAX_OPT: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V6Option {
    pub code: u16,
    pub data: Vec<u8>,
}

pub fn parse_v6_options(buf: &[u8]) -> Option<Vec<V6Option>> {
    let mut i = 0;
    let mut out = Vec::new();
    while i < buf.len() {
        if i + 4 > buf.len() {
            return None;
        }
        let code = u16::from_be_bytes([buf[i], buf[i + 1]]);
        let len = u16::from_be_bytes([buf[i + 2], buf[i + 3]]) as usize;
        i += 4;
        if len > MAX_OPT || i + len > buf.len() {
            return None;
        }
        out.push(V6Option {
            code,
            data: buf[i..i + len].to_vec(),
        });
        i += len;
    }
    Some(out)
}

pub fn encode_v6_options(opts: &[V6Option]) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    for o in opts {
        if o.data.len() > MAX_OPT {
            return None;
        }
        v.extend_from_slice(&o.code.to_be_bytes());
        v.extend_from_slice(&(o.data.len() as u16).to_be_bytes());
        v.extend_from_slice(&o.data);
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clientid_roundtrip() {
        let opts = vec![V6Option { code: OPT_CLIENTID, data: vec![0x00, 0x01, 0xaa, 0xbb] }];
        let b = encode_v6_options(&opts).unwrap();
        let p = parse_v6_options(&b).unwrap();
        assert_eq!(p, opts);
    }

    #[test]
    fn truncated_tlv_fails() {
        assert!(parse_v6_options(&[0x00, 0x01, 0x00, 0x04, 0x00]).is_none());
    }
}
