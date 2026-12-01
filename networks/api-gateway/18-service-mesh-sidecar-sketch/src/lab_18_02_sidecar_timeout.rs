//! Lab 18-02 — outbound timeout/retry budget
//! WHY: Retries without budget amplify outages.
//! WORKED EXAMPLE: timeout_ms=100; retries=2 → max_budget 300.
//! HARD MODE: Wipe; jittered backoff.

pub fn max_budget_ms(timeout_ms: u32, retries: u32) -> Option<u32> {
    if timeout_ms == 0 { return None; }
    timeout_ms.checked_mul(retries.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget() {
        assert_eq!(max_budget_ms(100, 2), Some(300));
    }
    #[test]
    fn zero_timeout() {
        assert_eq!(max_budget_ms(0, 2), None);
    }
}
