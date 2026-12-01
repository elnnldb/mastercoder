//! Lab 06-01 — Geneve encapsulation header (RFC 8926)
//!
//! **WHY:** OAM and critical option bits change forwarding semantics.
//! **HARD MODE:** Wipe; rebuild `parse_geneve`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeneveHeader {
    pub vni: u32,
    pub oam: bool,
    pub opt_len_words: u8,
}

pub fn parse_geneve(buf: &[u8]) -> Result<GeneveHeader, &'static str> {
    if buf.len() < 8 {
        return Err("short");
    }
    let ver = (buf[0] >> 6) & 0x3;
    if ver != 0 {
        return Err("bad-version");
    }
    let opt_len_words = buf[0] & 0x3F;
    let oam = buf[1] & 0x80 != 0;
    let vni = u32::from_be_bytes([0, buf[4], buf[5], buf[6]]) & 0x00FF_FFFF;
    let need = 8usize + (opt_len_words as usize) * 4;
    if buf.len() < need {
        return Err("short-options");
    }
    Ok(GeneveHeader {
        vni,
        oam,
        opt_len_words,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_base() {
        let buf = [0, 0x80, 0, 0, 0, 0, 0x01, 0];
        let g = parse_geneve(&buf).unwrap();
        assert!(g.oam);
        assert_eq!(g.vni, 1);
    }
}
