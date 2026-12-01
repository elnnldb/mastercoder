//! Lab 16-01 — Poison message → DLQ
//!
//! **WHY:** Poison messages loop forever without a DLQ and max-attempts policy.
//! **WORKED EXAMPLE:** bad msg fails 3× → DLQ; good msg commits.
//! **HARD MODE:** Wipe; add quarantine metrics; teach schema vs logic poison.

use std::collections::HashMap;

pub struct DlqWorker<T> {
    pub max_attempts: usize,
    pub dlq: Vec<T>,
    pub ok: Vec<T>,
    attempts: HashMap<i32, usize>,
}

impl<T: Clone> DlqWorker<T> {
    pub fn new(max_attempts: usize) -> Self {
        Self { max_attempts, dlq: Vec::new(), ok: Vec::new(), attempts: HashMap::new() }
    }
    pub fn handle<F: FnOnce(&T) -> Result<(), ()>>(&mut self, msg_id: i32, msg: T, fn_: F) {
        match fn_(&msg) {
            Ok(()) => {
                self.ok.push(msg);
                self.attempts.remove(&msg_id);
            }
            Err(()) => {
                let n = self.attempts.get(&msg_id).copied().unwrap_or(0) + 1;
                self.attempts.insert(msg_id, n);
                if n >= self.max_attempts {
                    self.dlq.push(msg);
                    self.attempts.remove(&msg_id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dlq() {
        let mut w = DlqWorker::new(3);
        for _ in 0..3 {
            w.handle(1, "x".to_string(), |_| Err(()));
        }
        assert_eq!(w.dlq, vec!["x".to_string()]);
        w.handle(2, "y".to_string(), |_| Ok(()));
        assert_eq!(w.ok, vec!["y".to_string()]);
    }
}

