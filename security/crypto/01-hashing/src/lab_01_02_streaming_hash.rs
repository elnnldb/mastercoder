//! Lab 01-02 — streaming hash
//!
//! **WHY:** Large files must be hashed incrementally without loading everything.
//!
//! **WORKED EXAMPLE:** update in chunks equals one-shot digest.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::digest::{Context, Digest, SHA256};

pub fn sha256_stream<'a, I>(chunks: I) -> Digest
where
    I: IntoIterator<Item = &'a [u8]>,
{
    let mut ctx = Context::new(&SHA256);
    for c in chunks {
        ctx.update(c);
    }
    ctx.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::digest::{digest, SHA256};

    #[test]
    fn chunks_match_oneshot() {
        let parts: &[&[u8]] = &[b"hel", b"lo ", b"world"];
        let streamed = sha256_stream(parts.iter().copied());
        let oneshot = digest(&SHA256, b"hello world");
        assert_eq!(streamed.as_ref(), oneshot.as_ref());
    }

    #[test]
    fn empty_stream() {
        let empty: &[&[u8]] = &[];
        let streamed = sha256_stream(empty.iter().copied());
        let oneshot = digest(&SHA256, b"");
        assert_eq!(streamed.as_ref(), oneshot.as_ref());
    }
}
