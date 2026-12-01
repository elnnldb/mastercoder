//! Lab 16-02 — Fallback on timeout
//!
//! **WHY:** Latency budgets trigger failover before hard abort.
//! **WORKED EXAMPLE:** If elapsed ≥ timeout, use fallback without calling primary result.
//! **HARD MODE:** Wipe; rebuild route_on_timeout.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Latency {
    pub elapsed_ms: u64,
    pub timeout_ms: u64,
}

pub fn timed_out(l: Latency) -> bool {
    l.elapsed_ms >= l.timeout_ms
}

pub fn pick_model(l: Latency) -> &'static str {
    if timed_out(l) {
        "fallback"
    } else {
        "primary"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_under_budget() {
        assert_eq!(
            pick_model(Latency {
                elapsed_ms: 50,
                timeout_ms: 100
            }),
            "primary"
        );
    }

    #[test]
    fn fallback_when_timed_out() {
        assert!(timed_out(Latency {
            elapsed_ms: 100,
            timeout_ms: 100
        }));
        assert_eq!(
            pick_model(Latency {
                elapsed_ms: 120,
                timeout_ms: 100
            }),
            "fallback"
        );
    }
}
