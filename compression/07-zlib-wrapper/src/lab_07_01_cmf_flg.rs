//! Lab 07-01 — RFC 1950 CMF/FLG header

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZlibHeader {
    pub cm: u8,
    pub cinfo: u8,
    pub fcheck: u8,
    pub fdict: bool,
    pub flevel: u8,
}

pub fn parse_zlib_header(buf: &[u8]) -> Result<ZlibHeader, &'static str> {
    if buf.len() < 2 {
        return Err("short");
    }
    let cmf = buf[0];
    let flg = buf[1];
    if ((cmf as u16) * 256 + flg as u16) % 31 != 0 {
        return Err("fcheck");
    }
    let cm = cmf & 0x0f;
    let cinfo = cmf >> 4;
    if cm != 8 {
        return Err("cm");
    }
    Ok(ZlibHeader {
        cm,
        cinfo,
        fcheck: flg & 0x1f,
        fdict: (flg & 0x20) != 0,
        flevel: flg >> 6,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_zlib_header() {
        // common: CMF=0x78 FLG=0x01 (or 0x9C etc) — 0x789C % 31 == 0
        let h = parse_zlib_header(&[0x78, 0x9C]).unwrap();
        assert_eq!(h.cm, 8);
        assert!(!h.fdict);
        assert!(parse_zlib_header(&[0x78, 0x00]).is_err());
    }
}
