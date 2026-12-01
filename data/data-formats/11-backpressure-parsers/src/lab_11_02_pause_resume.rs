//! Lab 11-02 — Pause when full / resume
//!
//! **WHY:** Signal upstream to pause; resume after consume.
//! **WORKED EXAMPLE:** hit high watermark → Paused; drain to low → Ready.
//! **HARD MODE:** Rebuild pause state machine.

use crate::lab_11_01_buffer_limit::{CappedBuf, FeedResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow { Ready, Paused }

#[derive(Debug)]
pub struct FlowBuf {
    inner: CappedBuf,
    high: usize,
    low: usize,
    state: Flow,
}

impl FlowBuf {
    pub fn new(cap: usize, high: usize, low: usize) -> Self {
        Self { inner: CappedBuf::new(cap), high, low, state: Flow::Ready }
    }
    pub fn feed(&mut self, chunk: &[u8]) -> Result<Flow, ()> {
        if self.inner.feed(chunk) == FeedResult::Rejected {
            self.state = Flow::Paused;
            return Err(());
        }
        if self.inner.len() >= self.high { self.state = Flow::Paused; }
        Ok(self.state)
    }
    pub fn drain(&mut self, n: usize) -> Flow {
        self.inner.drain_prefix(n);
        if self.inner.len() <= self.low { self.state = Flow::Ready; }
        self.state
    }
    pub fn state(&self) -> Flow { self.state }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_and_resume() {
        let mut f = FlowBuf::new(10, 4, 1);
        assert_eq!(f.feed(b"abcd").unwrap(), Flow::Paused);
        assert_eq!(f.drain(3), Flow::Ready);
        assert_eq!(f.state(), Flow::Ready);
    }
}
