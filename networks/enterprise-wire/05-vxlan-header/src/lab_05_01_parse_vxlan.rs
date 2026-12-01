//! Lab 05-01 — VXLAN header (RFC 7348)
//!
//! **WHY:** VNI lives in reserved field; must mask to 24 bits.
//! **HARD MODE:** Wipe; rebuild `parse_vxlan`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VxlanHeader {
    pub vni: u32,
    pub i_flag: bool,
}

pub fn parse_vxlan(buf: &[u8]) -> Result<VxlanHeader, &'static str> {
    if buf.len() < 8 {
        return Err("short");
    }
    let flags = buf[0];
    let i_flag = flags & 0x08 != 0;
    let vni = u32::from_be_bytes([0, buf[4], buf[5], buf[6]]) & 0x00FF_FFFF;
    Ok(VxlanHeader { vni, i_flag })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vni_extract() {
        let mut h = [0u8; 8];
        h[0] = 0x08;
        h[4] = 0x00;
        h[5] = 0x01;
        h[6] = 0x0A;
        let p = parse_vxlan(&h).unwrap();
        assert!(p.i_flag);
        assert_eq!(p.vni, 0x00010A);
    }
}
