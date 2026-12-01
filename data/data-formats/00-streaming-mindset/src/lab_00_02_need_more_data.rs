//! Lab 00-02 — NeedMoreData signal
//!
//! **WHY:** Distinguish incomplete input from hard parse errors.
//! **WORKED EXAMPLE:** 1-byte buffer for u16 → NeedMore; bad tag → Error.
//! **HARD MODE:** Rebuild ParseResult enum + try_u16.

#[derive(Debug, PartialEq, Eq)]
pub enum ParseResult<T> {
    Done(T),
    NeedMore { have: usize, need: usize },
    Error(&'static str),
}

pub fn try_u16_be(buf: &[u8]) -> ParseResult<u16> {
    if buf.len() < 2 {
        return ParseResult::NeedMore { have: buf.len(), need: 2 };
    }
    ParseResult::Done(u16::from_be_bytes([buf[0], buf[1]]))
}

pub fn try_tagged_u16(buf: &[u8]) -> ParseResult<u16> {
    if buf.is_empty() {
        return ParseResult::NeedMore { have: 0, need: 1 };
    }
    if buf[0] != 0x01 {
        return ParseResult::Error("bad tag");
    }
    match try_u16_be(&buf[1..]) {
        ParseResult::NeedMore { have, need } => ParseResult::NeedMore { have: have + 1, need: need + 1 },
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn need_more() {
        assert_eq!(try_u16_be(&[0x01]), ParseResult::NeedMore { have: 1, need: 2 });
        assert_eq!(try_u16_be(&[0x01, 0x02]), ParseResult::Done(0x0102));
    }
    #[test]
    fn hard_error() {
        assert_eq!(try_tagged_u16(&[0x99, 0x00, 0x01]), ParseResult::Error("bad tag"));
    }
}
