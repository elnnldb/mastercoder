//! Lab 02-01 — At-most-once delivery
//!
//! **WHY:** Fire-and-forget drops on failure — never duplicates, may lose.
//! **WORKED EXAMPLE:** failing consumer → message lost, not retried.
//! **HARD MODE:** Wipe; contrast with at-least-once; when is loss acceptable?

use std::collections::VecDeque;

pub struct AtMostOnceQueue<T> {
    buf: VecDeque<T>,
    pub lost: usize,
}

impl<T> Default for AtMostOnceQueue<T> {
    fn default() -> Self { Self::new() }
}

impl<T> AtMostOnceQueue<T> {
    pub fn new() -> Self { Self { buf: VecDeque::new(), lost: 0 } }
    pub fn publish(&mut self, msg: T) { self.buf.push_back(msg); }
    pub fn deliver_once<F: FnOnce(T) -> Result<(), ()>>(&mut self, consumer: F) {
        let Some(msg) = self.buf.pop_front() else { return; };
        if consumer(msg).is_err() {
            self.lost += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loss_on_failure() {
        let mut q = AtMostOnceQueue::new();
        q.publish("a".to_string());
        q.publish("b".to_string());
        q.deliver_once(|_| Err(()));
        assert_eq!(q.lost, 1);
        let mut got = Vec::new();
        q.deliver_once(|m| { got.push(m); Ok(()) });
        assert_eq!(got, vec!["b".to_string()]);
    }
}
