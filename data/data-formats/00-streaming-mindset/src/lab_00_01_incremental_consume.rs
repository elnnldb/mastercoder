//! Lab 00-01 — Incremental byte consume
//!
//! **WHY:** Streams arrive in chunks; parsers must consume incrementally.
//! **WORKED EXAMPLE:** feed b"hel" then b"lo" → consume 5 → "hello".
//! **HARD MODE:** Wipe; rebuild cursor without realloc each time.

#[derive(Debug, Default)]
pub struct ByteCursor {
    buf: Vec<u8>,
    pos: usize,
}

impl ByteCursor {
    pub fn new() -> Self { Self::default() }
    pub fn feed(&mut self, chunk: &[u8]) { self.buf.extend_from_slice(chunk); }
    pub fn remaining(&self) -> &[u8] { &self.buf[self.pos..] }
    pub fn consume(&mut self, n: usize) -> Option<Vec<u8>> {
        if self.remaining().len() < n { return None; }
        let out = self.remaining()[..n].to_vec();
        self.pos += n;
        Some(out)
    }
    pub fn compact(&mut self) {
        if self.pos > 0 { self.buf.drain(0..self.pos); self.pos = 0; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incremental() {
        let mut c = ByteCursor::new();
        c.feed(b"hel");
        assert!(c.consume(5).is_none());
        c.feed(b"lo!");
        assert_eq!(c.consume(5).unwrap(), b"hello");
        assert_eq!(c.remaining(), b"!");
    }
}
