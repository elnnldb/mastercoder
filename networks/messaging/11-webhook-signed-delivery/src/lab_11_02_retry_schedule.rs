//! Lab 11-02 — Webhook retry schedule
//!
//! **WHY:** Signed delivery still needs bounded retries on 5xx/timeouts.
//! **WORKED EXAMPLE:** Exponential backoff with max attempts.
//! **HARD MODE:** Wipe; rebuild. Authorized delivery only — no spam floods.

#[derive(Debug, Clone)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
}

impl RetryPolicy {
    pub fn delay_ms(&self, attempt: u32) -> Option<u64> {
        if attempt == 0 || attempt > self.max_attempts {
            return None;
        }
        let shift = (attempt - 1).min(16);
        Some(self.base_delay_ms.saturating_mul(1u64 << shift))
    }

    pub fn should_retry(&self, attempt: u32, status: u16) -> bool {
        attempt < self.max_attempts && (status == 0 || status >= 500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exponential_backoff() {
        let p = RetryPolicy {
            max_attempts: 4,
            base_delay_ms: 100,
        };
        assert_eq!(p.delay_ms(1), Some(100));
        assert_eq!(p.delay_ms(2), Some(200));
        assert_eq!(p.delay_ms(3), Some(400));
        assert_eq!(p.delay_ms(5), None);
    }

    #[test]
    fn retries_only_on_failures() {
        let p = RetryPolicy {
            max_attempts: 3,
            base_delay_ms: 10,
        };
        assert!(p.should_retry(1, 503));
        assert!(!p.should_retry(1, 200));
        assert!(!p.should_retry(3, 503));
    }
}
