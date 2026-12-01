//! Lab 04-02 — Exponential backoff with cap
//!
//! **WHY:** Unbounded backoff delays recovery; zero backoff stampedes.
//! **WORKED EXAMPLE:** attempt 0 → 0; then base * 2^(n-1) capped.
//! **HARD MODE:** Wipe; rebuild backoff_ms + total_budget helper.
//! Host façade — client retry pacing.

pub fn backoff_ms(attempt: u32, base_ms: u64, cap_ms: u64) -> u64 {
    if attempt == 0 || base_ms == 0 {
        return 0;
    }
    let shift = (attempt - 1).min(16);
    let raw = base_ms.saturating_mul(1u64 << shift);
    raw.min(cap_ms)
}

/// Sum of backoffs for attempts 1..=max_attempts (exclusive of the first try).
pub fn total_backoff_budget(max_attempts: u32, base_ms: u64, cap_ms: u64) -> u64 {
    (1..=max_attempts.saturating_sub(1))
        .map(|a| backoff_ms(a, base_ms, cap_ms))
        .fold(0u64, |acc, x| acc.saturating_add(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_then_caps() {
        assert_eq!(backoff_ms(0, 10, 1000), 0);
        assert_eq!(backoff_ms(1, 10, 1000), 10);
        assert_eq!(backoff_ms(2, 10, 1000), 20);
        assert_eq!(backoff_ms(3, 10, 1000), 40);
        assert_eq!(backoff_ms(10, 10, 100), 100);
    }

    #[test]
    fn zero_base_and_budget() {
        assert_eq!(backoff_ms(3, 0, 100), 0);
        // attempts 1..2 → backoff(1)+backoff(2) = 10+20
        assert_eq!(total_backoff_budget(3, 10, 1000), 30);
    }
}
