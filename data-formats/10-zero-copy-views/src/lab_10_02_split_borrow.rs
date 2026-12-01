//! Lab 10-02 — Split borrow without alloc
//!
//! **WHY:** Split a buffer into header/body views without copying.
//! **WORKED EXAMPLE:** split_at_checked(hdr_len).
//! **HARD MODE:** Rebuild safe split helper.

pub fn split_header(buf: &[u8], hdr_len: usize) -> Option<(&[u8], &[u8])> {
    if hdr_len > buf.len() { None } else { Some(buf.split_at(hdr_len)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split() {
        let (h, b) = split_header(b"HDRDbody", 4).unwrap();
        assert_eq!(h, b"HDRD");
        assert_eq!(b, b"body");
        assert!(split_header(b"ab", 5).is_none());
    }
}
