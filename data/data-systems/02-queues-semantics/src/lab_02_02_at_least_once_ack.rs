//! Lab 02-02 — At-least-once with ack
//!
//! **WHY:** Retry until ack — may duplicate; consumer must be prepared.
//! **WORKED EXAMPLE:** fail then succeed → same message delivered twice until ack.
//! **HARD MODE:** Wipe; add visibility timeout; teach idempotent consumers.

use std::collections::VecDeque;

pub struct AtLeastOnceQueue<T> {
    pending: VecDeque<T>,
    inflight: Option<T>,
    pub deliveries: usize,
}

impl<T: Clone> Default for AtLeastOnceQueue<T> {
    fn default() -> Self { Self::new() }
}

impl<T: Clone> AtLeastOnceQueue<T> {
    pub fn new() -> Self { Self { pending: VecDeque::new(), inflight: None, deliveries: 0 } }
    pub fn publish(&mut self, msg: T) { self.pending.push_back(msg); }
    pub fn deliver<F: FnOnce(&T) -> Result<(), ()>>(&mut self, consumer: F) -> bool {
        if self.inflight.is_none() {
            self.inflight = self.pending.pop_front();
        }
        let Some(msg) = self.inflight.clone() else { return false; };
        self.deliveries += 1;
        match consumer(&msg) {
            Ok(()) => { self.inflight = None; true }
            Err(()) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_until_ack() {
        let mut q = AtLeastOnceQueue::new();
        q.publish("x".to_string());
        let mut n = 0;
        assert!(!q.deliver(|_| { n += 1; if n < 2 { Err(()) } else { Ok(()) } }));
        assert!(q.deliver(|_| { n += 1; Ok(()) }));
        assert_eq!(q.deliveries, 2);
    }
}
