//! Lab 12-02 — Hello fields sketch
//!
//! **WHY:** Hello body carries network mask, hello interval, options, dead interval, etc.
//! **WORKED EXAMPLE:** Parse first fields of Hello body after 24-byte header.
//! **HARD MODE:** Wipe; rebuild body offsets.
//! DEFENSIVE — light sketch only.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OspfHelloLite {
    pub network_mask: [u8; 4],
    pub hello_interval: u16,
    pub options: u8,
    pub rtr_pri: u8,
    pub router_dead_interval: u32,
}

pub fn parse_hello_body(body: &[u8]) -> Option<OspfHelloLite> {
    if body.len() < 12 {
        return None;
    }
    let mut network_mask = [0u8; 4];
    network_mask.copy_from_slice(&body[0..4]);
    Some(OspfHelloLite {
        network_mask,
        hello_interval: u16::from_be_bytes([body[4], body[5]]),
        options: body[6],
        rtr_pri: body[7],
        router_dead_interval: u32::from_be_bytes([body[8], body[9], body[10], body[11]]),
    })
}

pub fn encode_hello_body(h: &OspfHelloLite) -> [u8; 12] {
    let mut o = [0u8; 12];
    o[0..4].copy_from_slice(&h.network_mask);
    o[4..6].copy_from_slice(&h.hello_interval.to_be_bytes());
    o[6] = h.options;
    o[7] = h.rtr_pri;
    o[8..12].copy_from_slice(&h.router_dead_interval.to_be_bytes());
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_lite_roundtrip() {
        let h = OspfHelloLite {
            network_mask: [255, 255, 255, 0],
            hello_interval: 10,
            options: 0x02,
            rtr_pri: 1,
            router_dead_interval: 40,
        };
        let b = encode_hello_body(&h);
        assert_eq!(parse_hello_body(&b).unwrap(), h);
    }

    #[test]
    fn short_fails() {
        assert!(parse_hello_body(&[0u8; 8]).is_none());
    }
}
