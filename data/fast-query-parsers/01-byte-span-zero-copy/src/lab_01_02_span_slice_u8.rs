//! Lab 01-02 — Span over &[u8]
//!
//! **WHY:** Binary / CSV / JSON bytes share the same span discipline.
//! **WORKED EXAMPLE:** Slice view with pointer equality proof.
//! **HARD MODE:** Wipe; rebuild slice_span.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteSpan {
    pub start: usize,
    pub end: usize,
}

pub fn slice_span<'a>(buf: &'a [u8], sp: ByteSpan) -> Option<&'a [u8]> {
    if sp.start > sp.end || sp.end > buf.len() {
        return None;
    }
    Some(&buf[sp.start..sp.end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_copy_bytes() {
        let buf = b"hello,world";
        let sp = ByteSpan { start: 6, end: 11 };
        let v = slice_span(buf, sp).unwrap();
        assert_eq!(v, b"world");
        assert_eq!(v.as_ptr(), buf[6..].as_ptr());
    }

    #[test]
    fn oob_none() {
        assert!(slice_span(b"ab", ByteSpan { start: 0, end: 3 }).is_none());
    }
}
