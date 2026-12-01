//! Lab 04-01 — RPC retry decision
//!
//! **WHY:** Retrying non-idempotent POSTs duplicates side effects.
//! **HARD MODE:** Wipe; rebuild should_retry.

#[derive(Debug, Clone, Copy)]
pub struct RetryCtx {
    pub idempotent: bool,
    pub has_idem_key: bool,
    pub attempt: u32,
    pub max_attempts: u32,
    pub retriable_fail: bool,
    pub expired: bool,
}

pub fn should_retry(c: RetryCtx) -> bool {
    if c.expired || !c.retriable_fail {
        return false;
    }
    if c.attempt >= c.max_attempts {
        return false;
    }
    c.idempotent || c.has_idem_key
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> RetryCtx {
        RetryCtx {
            idempotent: true,
            has_idem_key: false,
            attempt: 1,
            max_attempts: 3,
            retriable_fail: true,
            expired: false,
        }
    }

    #[test]
    fn retries_idempotent() {
        assert!(should_retry(base()));
    }

    #[test]
    fn blocks_non_idempotent_without_key() {
        let mut c = base();
        c.idempotent = false;
        assert!(!should_retry(c));
        c.has_idem_key = true;
        assert!(should_retry(c));
    }

    #[test]
    fn respects_budget_and_attempts() {
        let mut c = base();
        c.expired = true;
        assert!(!should_retry(c));
        c.expired = false;
        c.attempt = 3;
        assert!(!should_retry(c));
    }
}
