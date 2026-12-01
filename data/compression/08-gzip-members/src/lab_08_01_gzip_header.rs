//! Lab 08-01 — RFC 1952 member header (fixed 10-byte start)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GzipHeader {
    pub cm: u8,
    pub flg: u8,
    pub mtime: u32,
    pub xfl: u8,
    pub os: u8,
}

pub fn parse_gzip_header(buf: &[u8]) -> Result<GzipHeader, &'static str> {
    if buf.len() < 10 {
        return Err("short");
    }
    if buf[0] != 0x1f || buf[1] != 0x8b {
        return Err("magic");
    }
    let cm = buf[2];
    if cm != 8 {
        return Err("cm");
    }
    let flg = buf[3];
    let mtime = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
    Ok(GzipHeader {
        cm,
        flg,
        mtime,
        xfl: buf[8],
        os: buf[9],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal() {
        let mut buf = vec![0x1fu8, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];
        let h = parse_gzip_header(&buf).unwrap();
        assert_eq!(h.cm, 8);
        assert_eq!(h.os, 0xff);
        buf[0] = 0;
        assert!(parse_gzip_header(&buf).is_err());
    }
}
