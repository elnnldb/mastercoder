//! Lab 01-01 — Parse RADIUS packet header (RFC 2865)
//!
//! **WHY:** Length field must bound attribute walk; short buffers fail closed.
//! **HARD MODE:** Wipe; rebuild `parse_radius_header`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadiusHeader {
    pub code: u8,
    pub identifier: u8,
    pub length: u16,
}

pub const ACCESS_REQUEST: u8 = 1;

pub fn parse_radius_header(buf: &[u8]) -> Result<RadiusHeader, &'static str> {
    if buf.len() < 20 {
        return Err("short-header");
    }
    let code = buf[0];
    let identifier = buf[1];
    let length = u16::from_be_bytes([buf[2], buf[3]]);
    if length < 20 {
        return Err("length-too-small");
    }
    if (length as usize) > buf.len() {
        return Err("length-exceeds-buffer");
    }
    Ok(RadiusHeader {
        code,
        identifier,
        length,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(len: u16) -> Vec<u8> {
        let mut v = vec![ACCESS_REQUEST, 42, (len >> 8) as u8, (len & 0xff) as u8];
        v.extend(std::iter::repeat(0u8).take(len as usize - 4));
        v
    }

    #[test]
    fn parses_valid() {
        let buf = sample(24);
        let h = parse_radius_header(&buf).unwrap();
        assert_eq!(h.code, ACCESS_REQUEST);
        assert_eq!(h.length, 24);
    }

    #[test]
    fn fail_closed() {
        assert_eq!(parse_radius_header(&[1, 2, 3]), Err("short-header"));
        let mut bad = sample(24);
        bad[2] = 0;
        bad[3] = 16;
        assert_eq!(parse_radius_header(&bad), Err("length-too-small"));
    }
}
