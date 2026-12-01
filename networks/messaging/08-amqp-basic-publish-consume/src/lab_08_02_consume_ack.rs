//! Lab 08-02 — Consume + ack
//!
//! **WHY:** At-least-once buses require explicit ack/nack of deliveries.
//! **WORKED EXAMPLE:** Delivery tag ledger; ack removes, nack requeues flag.
//! **HARD MODE:** Wipe; rebuild ack ledger.

#[derive(Debug, Default)]
pub struct Consumer {
    outstanding: Vec<u64>,
    requeue: Vec<u64>,
}

impl Consumer {
    pub fn deliver(&mut self, tag: u64) {
        self.outstanding.push(tag);
    }

    pub fn ack(&mut self, tag: u64) -> bool {
        if let Some(i) = self.outstanding.iter().position(|&t| t == tag) {
            self.outstanding.remove(i);
            true
        } else {
            false
        }
    }

    pub fn nack_requeue(&mut self, tag: u64) -> bool {
        if self.ack(tag) {
            self.requeue.push(tag);
            true
        } else {
            false
        }
    }

    pub fn outstanding_count(&self) -> usize {
        self.outstanding.len()
    }

    pub fn requeued(&self) -> &[u64] {
        &self.requeue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ack_clears_outstanding() {
        let mut c = Consumer::default();
        c.deliver(1);
        c.deliver(2);
        assert!(c.ack(1));
        assert_eq!(c.outstanding_count(), 1);
        assert!(!c.ack(1));
    }

    #[test]
    fn nack_requeues() {
        let mut c = Consumer::default();
        c.deliver(9);
        assert!(c.nack_requeue(9));
        assert_eq!(c.requeued(), &[9]);
        assert_eq!(c.outstanding_count(), 0);
    }
}
