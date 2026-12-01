//! Lab 12-01 — Sniff gzip / zlib / unknown(raw)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Gzip,
    Zlib,
    Unknown,
}

pub fn sniff(buf: &[u8]) -> Format {
    if buf.len() >= 2 && buf[0] == 0x1f && buf[1] == 0x8b {
        return Format::Gzip;
    }
    if buf.len() >= 2 {
        let cmf = buf[0];
        let flg = buf[1];
        let cm = cmf & 0x0f;
        if cm == 8 && ((cmf as u16) * 256 + flg as u16) % 31 == 0 {
            return Format::Zlib;
        }
    }
    Format::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects() {
        assert_eq!(sniff(&[0x1f, 0x8b, 8]), Format::Gzip);
        assert_eq!(sniff(&[0x78, 0x9C]), Format::Zlib);
        assert_eq!(sniff(&[0x01, 0x02]), Format::Unknown);
    }
}
