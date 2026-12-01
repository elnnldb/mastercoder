//! Lab 13-01 — metrics threshold
//!
//! **WHY:** Canary gates compare live metrics to thresholds.
//! **WORKED EXAMPLE:** error_rate <= max_error && p99_ms <= max_p99.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub error_rate: f64,
    pub p99_ms: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Threshold {
    pub max_error: f64,
    pub max_p99_ms: f64,
}

pub fn within_threshold(m: Metrics, t: Threshold) -> bool {
    m.error_rate <= t.max_error && m.p99_ms <= t.max_p99_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_fail() {
        let t = Threshold { max_error: 0.01, max_p99_ms: 200.0 };
        assert!(within_threshold(Metrics { error_rate: 0.005, p99_ms: 150.0 }, t));
        assert!(!within_threshold(Metrics { error_rate: 0.05, p99_ms: 150.0 }, t));
    }
}

