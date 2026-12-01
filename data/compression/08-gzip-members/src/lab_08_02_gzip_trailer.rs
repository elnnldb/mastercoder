//! Lab 08-02 — Trailer: CRC32 (4) + ISIZE (4) little-endian

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GzipTrailer {
    pub crc32: u32,
    pub isize: u32,
}

pub fn parse_gzip_trailer(buf: &[u8]) -> Result<GzipTrailer, &'static str> {
    if buf.len() < 8 {
        return Err("short");
    }
    Ok(GzipTrailer {
        crc32: u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]),
        isize: u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]),
    })
}

pub fn isize_matches(trailer: GzipTrailer, uncompressed_len: usize) -> bool {
    trailer.isize as usize == (uncompressed_len & 0xffff_ffff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trailer() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&0xA1B2C3D4u32.to_le_bytes());
        buf.extend_from_slice(&5u32.to_le_bytes());
        let t = parse_gzip_trailer(&buf).unwrap();
        assert_eq!(t.crc32, 0xA1B2C3D4);
        assert!(isize_matches(t, 5));
        assert!(!isize_matches(t, 6));
    }
}
