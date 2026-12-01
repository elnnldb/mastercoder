//! Lab 11-01 — Queue cap
//!
//! **WHY:** Unbounded queues OOM under load.
//! **WORKED EXAMPLE:** enqueue respects capacity.
//! **HARD MODE:** Wipe; rebuild BatchQueue.
//! **FIDELITY:** Bounded queue sketch.

#[derive(Debug)]
pub struct BatchQueue {
    buf: Vec<String>,
    pub cap: usize,
}

impl BatchQueue {
    pub fn new(cap: usize) -> Self {
        Self {
            buf: Vec::new(),
            cap,
        }
    }

    pub fn enqueue(&mut self, item: String) -> bool {
        if self.buf.len() >= self.cap {
            return false;
        }
        self.buf.push(item);
        true
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn flush(&mut self) -> Vec<String> {
        std::mem::take(&mut self.buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_cap() {
        let mut q = BatchQueue::new(2);
        assert!(q.enqueue("a".into()));
        assert!(q.enqueue("b".into()));
        assert!(!q.enqueue("c".into()));
        assert_eq!(q.len(), 2);
        assert_eq!(q.flush(), vec!["a", "b"]);
        assert_eq!(q.len(), 0);
    }
}
