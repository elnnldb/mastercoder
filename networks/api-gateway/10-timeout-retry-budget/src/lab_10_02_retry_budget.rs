//! Lab 10-02 — Retry budget / cap
//!
//! **WHY:** Unbounded retries amplify outages; budgets cap attempts.
//! **WORKED EXAMPLE:** Attempt counter + retryable status gate.
//! **HARD MODE:** Wipe; rebuild retry budget.

#[derive(Debug, Clone)]
pub struct RetryBudget {
    pub max_attempts: u32,
    pub attempts: u32,
}

impl RetryBudget {
    pub fn new(max_attempts: u32) -> Self {
        Self {
            max_attempts,
            attempts: 0,
        }
    }

    pub fn can_retry(&self, status: u16) -> bool {
        self.attempts < self.max_attempts && is_retryable(status)
    }

    pub fn record_attempt(&mut self) {
        self.attempts = self.attempts.saturating_add(1);
    }
}

pub fn is_retryable(status: u16) -> bool {
    matches!(status, 408 | 429 | 502 | 503 | 504)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_retries() {
        let mut b = RetryBudget::new(2);
        assert!(b.can_retry(503));
        b.record_attempt();
        b.record_attempt();
        assert!(!b.can_retry(503));
        assert!(!b.can_retry(400));
    }
}
