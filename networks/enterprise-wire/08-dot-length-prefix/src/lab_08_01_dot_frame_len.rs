//! Lab 08-01 — DoT length-prefixed DNS message (RFC 7858)
//!
//! **WHY:** Two-byte length prefixes must bound subsequent DNS parse.
//! **HARD MODE:** Wipe; rebuild `parse_dot_length`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DotFrame {
    pub length: u16,
}

pub fn parse_dot_length(buf: &[u8]) -> Result<DotFrame, &'static str> {
    if buf.len() < 2 {
        return Err("short");
    }
    let length = u16::from_be_bytes([buf[0], buf[1]]);
    if length == 0 {
        return Err("zero-length");
    }
    if buf.len() < 2 + length as usize {
        return Err("short-payload");
    }
    Ok(DotFrame { length })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok() {
        let buf = [0, 4, 1, 2, 3, 4];
        assert_eq!(parse_dot_length(&buf).unwrap().length, 4);
    }

    #[test]
    fn short_payload() {
        assert_eq!(parse_dot_length(&[0, 10, 1]), Err("short-payload"));
    }
}
