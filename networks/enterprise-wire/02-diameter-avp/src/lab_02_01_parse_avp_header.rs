//! Lab 02-01 — Parse Diameter AVP header (RFC 6733)
//!
//! **WHY:** V-flag and length field bound the value slice; fail closed on truncation.
//! **HARD MODE:** Wipe; rebuild `parse_avp_header`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvpHeader {
    pub code: u32,
    pub vendor: Option<u32>,
    pub length: u32,
}

pub fn parse_avp_header(buf: &[u8]) -> Result<(AvpHeader, usize), &'static str> {
    if buf.len() < 8 {
        return Err("short-avp");
    }
    let code = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]);
    let flags = buf[4];
    let length = u32::from_be_bytes([0, buf[5], buf[6], buf[7]]);
    if length < 8 {
        return Err("length-too-small");
    }
    if (length as usize) > buf.len() {
        return Err("length-exceeds-buffer");
    }
    let pad = (4 - (length % 4)) % 4;
    let total = length as usize + pad as usize;
    if total > buf.len() {
        return Err("padding-exceeds-buffer");
    }
    let vendor = if flags & 0x80 != 0 {
        if buf.len() < 12 {
            return Err("missing-vendor-id");
        }
        Some(u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]))
    } else {
        None
    };
    Ok((
        AvpHeader {
            code,
            vendor,
            length,
        },
        total,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_without_vendor() {
        let buf = [0, 0, 0, 1, 0, 0, 0, 8];
        let (h, consumed) = parse_avp_header(&buf).unwrap();
        assert_eq!(h.code, 1);
        assert_eq!(consumed, 8);
        assert!(h.vendor.is_none());
    }

    #[test]
    fn fails_truncated() {
        assert_eq!(parse_avp_header(&[0, 0, 0]), Err("short-avp"));
    }
}
