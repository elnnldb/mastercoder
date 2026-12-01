//! Lab 11-02 — Drop counter
//!
//! **WHY:** No silent loss of accepted pressure without metric.
//! **WORKED EXAMPLE:** drops increments when full.
//! **HARD MODE:** Wipe; rebuild InstrumentedQueue.
//! **FIDELITY:** Explicit drop metric — never silent.

#[derive(Debug, Default)]
pub struct InstrumentedQueue {
    buf: Vec<String>,
    pub cap: usize,
    pub drops: u64,
    pub enqueued: u64,
}

impl InstrumentedQueue {
    pub fn new(cap: usize) -> Self {
        Self {
            buf: Vec::new(),
            cap,
            drops: 0,
            enqueued: 0,
        }
    }

    pub fn try_enqueue(&mut self, item: String) -> bool {
        if self.buf.len() >= self.cap {
            self.drops = self.drops.saturating_add(1);
            return false;
        }
        self.buf.push(item);
        self.enqueued = self.enqueued.saturating_add(1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_counter_increments() {
        let mut q = InstrumentedQueue::new(1);
        assert!(q.try_enqueue("a".into()));
        assert!(!q.try_enqueue("b".into()));
        assert!(!q.try_enqueue("c".into()));
        assert_eq!(q.drops, 2);
        assert_eq!(q.enqueued, 1);
    }
}
