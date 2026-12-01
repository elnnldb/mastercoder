//! Lab 21-02 — CBOR indefinite deny + bomb caps
//!
//! **WHY:** Hostile CBOR uses indefinite and huge lengths to DoS parsers.
//! **WORKED EXAMPLE:** 0x5f indefinite bytes → reject; len>max → reject.
//! **HARD MODE:** Wipe; add map-entry caps.

use crate::lab_21_01_cbor_header::{decode_header, Header};

#[derive(Debug, Clone, Copy)]
pub struct Caps {
    pub max_len: u64,
    pub allow_indefinite: bool,
}

pub fn accept_header(buf: &[u8], caps: Caps) -> Result<Header, &'static str> {
    let b0 = *buf.first().ok_or("empty")?;
    let ai = b0 & 0x1f;
    if ai == 31 {
        return if caps.allow_indefinite {
            Err("indefinite not implemented in sketch")
        } else {
            Err("indefinite denied")
        };
    }
    let (h, _) = decode_header(buf).ok_or("bad header")?;
    let len = match h {
        Header::BytesLen(n) | Header::TextLen(n) | Header::ArrayLen(n) => n,
        Header::Unsigned(_) => 0,
    };
    if len > caps.max_len {
        return Err("oversize");
    }
    Ok(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_indefinite_bytes() {
        let caps = Caps { max_len: 1024, allow_indefinite: false };
        assert_eq!(accept_header(&[0x5f], caps), Err("indefinite denied"));
    }

    #[test]
    fn oversize_text() {
        // major text=3, ai=26 → 4-byte length 0x00010000
        let buf = [0x7a, 0x00, 0x01, 0x00, 0x00];
        let caps = Caps { max_len: 64, allow_indefinite: false };
        assert_eq!(accept_header(&buf, caps), Err("oversize"));
    }

    #[test]
    fn ok_small_array() {
        let caps = Caps { max_len: 8, allow_indefinite: false };
        assert!(accept_header(&[0x83], caps).is_ok());
    }
}
