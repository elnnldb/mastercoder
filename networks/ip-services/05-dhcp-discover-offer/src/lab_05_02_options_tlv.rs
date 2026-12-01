//! Lab 05-02 — DHCP options TLV
//!
//! **WHY:** Options are code/len/value; 255 ends; 0 pads.
//! **WORKED EXAMPLE:** Parse message-type (53) and end from a TLV stream.
//! **HARD MODE:** Wipe; rebuild TLV walk with length caps.
//! DEFENSIVE — fail-closed on oversize option lengths.

pub const OPT_PAD: u8 = 0;
pub const OPT_END: u8 = 255;
pub const OPT_MSG_TYPE: u8 = 53;
pub const MAX_OPT_LEN: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DhcpOption {
    pub code: u8,
    pub data: Vec<u8>,
}

pub fn parse_options(buf: &[u8]) -> Option<Vec<DhcpOption>> {
    let mut i = 0;
    let mut out = Vec::new();
    while i < buf.len() {
        let code = buf[i];
        i += 1;
        if code == OPT_PAD {
            continue;
        }
        if code == OPT_END {
            return Some(out);
        }
        if i >= buf.len() {
            return None;
        }
        let len = buf[i] as usize;
        i += 1;
        if len > MAX_OPT_LEN || i + len > buf.len() {
            return None;
        }
        out.push(DhcpOption {
            code,
            data: buf[i..i + len].to_vec(),
        });
        i += len;
    }
    None // missing END
}

pub fn encode_options(opts: &[DhcpOption]) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    for o in opts {
        if o.data.len() > MAX_OPT_LEN {
            return None;
        }
        v.push(o.code);
        v.push(o.data.len() as u8);
        v.extend_from_slice(&o.data);
    }
    v.push(OPT_END);
    Some(v)
}

pub fn message_type(opts: &[DhcpOption]) -> Option<u8> {
    opts.iter().find(|o| o.code == OPT_MSG_TYPE).and_then(|o| o.data.first().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discover_msg_type() {
        let opts = vec![DhcpOption { code: OPT_MSG_TYPE, data: vec![1] }]; // DISCOVER
        let b = encode_options(&opts).unwrap();
        let p = parse_options(&b).unwrap();
        assert_eq!(message_type(&p), Some(1));
    }

    #[test]
    fn offer_msg_type() {
        let opts = vec![DhcpOption { code: OPT_MSG_TYPE, data: vec![2] }]; // OFFER
        let b = encode_options(&opts).unwrap();
        assert_eq!(message_type(&parse_options(&b).unwrap()), Some(2));
    }

    #[test]
    fn oversize_option_fails() {
        let mut bad = vec![OPT_MSG_TYPE, 5];
        bad.extend_from_slice(&[0, 0, 0]); // claims len=5 but only 3 bytes
        assert!(parse_options(&bad).is_none());
    }
}
