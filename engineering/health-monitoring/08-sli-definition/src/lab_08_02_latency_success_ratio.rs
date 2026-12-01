//! Lab 08-02 — Latency success ratio
//!
//! **WHY:** Latency SLI counts requests under a threshold as good.
//! **WORKED EXAMPLE:** good_under_ms / total.
//! **HARD MODE:** Wipe; rebuild latency_sli.

pub fn latency_sli(good_under_threshold: u64, total: u64) -> Option<f64> {
    if total == 0 {
        None
    } else {
        Some(good_under_threshold as f64 / total as f64)
    }
}

pub fn is_good_latency(latency_ms: u64, threshold_ms: u64) -> bool {
    latency_ms <= threshold_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_good() {
        assert!(is_good_latency(80, 100));
        assert!(!is_good_latency(150, 100));
        let s = latency_sli(90, 100).unwrap();
        assert!((s - 0.9).abs() < 1e-9);
    }
}
