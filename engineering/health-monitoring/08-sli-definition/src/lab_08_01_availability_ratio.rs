//! Lab 08-01 — Availability ratio from counters
//!
//! **WHY:** Availability SLI = successful / valid requests.
//! **WORKED EXAMPLE:** Ratio from success + total counters.
//! **HARD MODE:** Wipe; rebuild availability_sli.

pub fn availability_sli(success: u64, total: u64) -> Option<f64> {
    if total == 0 {
        None
    } else {
        Some(success as f64 / total as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_ratio() {
        let s = availability_sli(99, 100).unwrap();
        assert!((s - 0.99).abs() < 1e-9);
    }

    #[test]
    fn empty_window_none() {
        assert!(availability_sli(0, 0).is_none());
    }
}
