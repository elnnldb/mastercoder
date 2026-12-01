//! Lab 21-01 — CBOR header decode
//!
//! **WHY:** Correct major/additional parsing is the root of every CBOR consumer.
//! **WORKED EXAMPLE:** 0x18 0x2a → unsigned 42; 0x83 → array len 3.
//! **HARD MODE:** Wipe; decode negative/tag headers too.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Major {
    Unsigned,
    Negative,
    Bytes,
    Text,
    Array,
    Map,
    Tag,
    SimpleOrFloat,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Header {
    Unsigned(u64),
    BytesLen(u64),
    TextLen(u64),
    ArrayLen(u64),
}

pub fn major_of(b0: u8) -> Major {
    match b0 >> 5 {
        0 => Major::Unsigned,
        1 => Major::Negative,
        2 => Major::Bytes,
        3 => Major::Text,
        4 => Major::Array,
        5 => Major::Map,
        6 => Major::Tag,
        _ => Major::SimpleOrFloat,
    }
}

fn read_addinfo(buf: &[u8], ai: u8) -> Option<(u64, usize)> {
    match ai {
        0..=23 => Some((ai as u64, 1)),
        24 => buf.get(1).map(|v| (*v as u64, 2)),
        25 => buf.get(1..3).map(|s| (u64::from(u16::from_be_bytes([s[0], s[1]])), 3)),
        26 => buf.get(1..5).map(|s| {
            let mut a = [0u8; 4];
            a.copy_from_slice(s);
            (u64::from(u32::from_be_bytes(a)), 5)
        }),
        27 => buf.get(1..9).map(|s| {
            let mut a = [0u8; 8];
            a.copy_from_slice(s);
            (u64::from_be_bytes(a), 9)
        }),
        _ => None, // indefinite / reserved
    }
}

pub fn decode_header(buf: &[u8]) -> Option<(Header, usize)> {
    let b0 = *buf.first()?;
    let major = major_of(b0);
    let ai = b0 & 0x1f;
    let (n, used) = read_addinfo(buf, ai)?;
    let h = match major {
        Major::Unsigned => Header::Unsigned(n),
        Major::Bytes => Header::BytesLen(n),
        Major::Text => Header::TextLen(n),
        Major::Array => Header::ArrayLen(n),
        _ => return None,
    };
    Some((h, used))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsigned_inline() {
        let (h, n) = decode_header(&[0x0a]).unwrap();
        assert_eq!(h, Header::Unsigned(10));
        assert_eq!(n, 1);
    }

    #[test]
    fn unsigned_one_byte() {
        let (h, n) = decode_header(&[0x18, 0x2a]).unwrap();
        assert_eq!(h, Header::Unsigned(42));
        assert_eq!(n, 2);
    }

    #[test]
    fn array_len_three() {
        let (h, _) = decode_header(&[0x83]).unwrap();
        assert_eq!(h, Header::ArrayLen(3));
    }

    #[test]
    fn major_bits() {
        assert_eq!(major_of(0x83), Major::Array);
        assert_eq!(major_of(0x58), Major::Bytes);
    }
}
