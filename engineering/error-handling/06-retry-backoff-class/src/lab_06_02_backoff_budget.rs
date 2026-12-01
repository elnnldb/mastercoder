//! Lab 06-02 — Exponential backoff with jitter cap
//!
//! **WHY:** Synchronized retries create thundering herds.
//! **WORKED EXAMPLE:** delay = min(cap, base * 2^attempt) + jitter_bounded.
//! **HARD MODE:** Cap and budget enforced; overflow-safe.
//!
//! Failure modes: uncapped-delay · overflow · negative-jitter

pub fn backoff_ms(base: u32, attempt: u32, cap: u32, jitter: u32, jitter_cap: u32) -> Result<u32, &'static str> {
    if base == 0 || cap == 0 {
        return Err("zero-base-or-cap");
    }
    if jitter > jitter_cap {
        return Err("jitter-over-cap");
    }
    let exp = attempt.min(16);
    let growth = base.saturating_mul(1u32.checked_shl(exp).unwrap_or(u32::MAX));
    let capped = growth.min(cap);
    Ok(capped.saturating_add(jitter.min(jitter_cap)))
}

pub fn within_budget(total_ms: u32, next_ms: u32, budget_ms: u32) -> Result<u32, &'static str> {
    if budget_ms == 0 {
        return Err("zero-budget");
    }
    let sum = total_ms.saturating_add(next_ms);
    if sum > budget_ms {
        return Err("budget-exhausted");
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_then_caps() {
        assert_eq!(backoff_ms(10, 0, 1000, 0, 50).unwrap(), 10);
        assert_eq!(backoff_ms(10, 1, 1000, 0, 50).unwrap(), 20);
        assert_eq!(backoff_ms(10, 10, 100, 5, 50).unwrap(), 105);
    }

    #[test]
    fn jitter_over_cap_closed() {
        assert_eq!(backoff_ms(10, 1, 1000, 80, 50), Err("jitter-over-cap"));
    }

    #[test]
    fn budget_gate() {
        assert_eq!(within_budget(900, 50, 1000).unwrap(), 950);
        assert_eq!(within_budget(900, 200, 1000), Err("budget-exhausted"));
    }
}
