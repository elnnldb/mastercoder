//! Lab 11-01 — Parser buffer limit
//!
//! **WHY:** Backpressure starts with a hard cap on buffered bytes.
//! **WORKED EXAMPLE:** feed beyond cap → Rejected.
//! **HARD MODE:** Rebuild capped buffer.

#[derive(Debug)]
pub struct CappedBuf { buf: Vec<u8>, cap: usize }

#[derive(Debug, PartialEq, Eq)]
pub enum FeedResult { Ok, Rejected }

impl CappedBuf {
    pub fn new(cap: usize) -> Self { Self { buf: Vec::new(), cap } }
    pub fn cap(&self) -> usize { self.cap }
    pub fn feed(&mut self, chunk: &[u8]) -> FeedResult {
        if self.buf.len() + chunk.len() > self.cap { return FeedResult::Rejected; }
        self.buf.extend_from_slice(chunk);
        FeedResult::Ok
    }
    pub fn len(&self) -> usize { self.buf.len() }
    pub fn clear(&mut self) { self.buf.clear(); }
    pub fn drain_prefix(&mut self, n: usize) {
        let n = n.min(self.buf.len());
        self.buf.drain(0..n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_over_cap() {
        let mut b = CappedBuf::new(4);
        assert_eq!(b.feed(b"abc"), FeedResult::Ok);
        assert_eq!(b.feed(b"zz"), FeedResult::Rejected);
        assert_eq!(b.len(), 3);
    }
}
