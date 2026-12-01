//! Lab 09-02 — Coverage threshold
//!
//! **WHY:** Coverage is a floor, not a goal. Gate merges below threshold.
//! **WORKED EXAMPLE:** 82% vs 80% floor passes; 79% fails.
//! **HARD MODE:** blank and rebuild.

pub fn coverage_pct(covered: u32, total: u32) -> Result<f64, &'static str> {
    if total == 0 {
        return Err("total");
    }
    Ok(100.0 * covered as f64 / total as f64)
}

pub fn meets_threshold(covered: u32, total: u32, floor: f64) -> bool {
    coverage_pct(covered, total).map(|p| p >= floor).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold() {
        assert!((coverage_pct(82, 100).unwrap() - 82.0).abs() < 1e-9);
        assert!(meets_threshold(82, 100, 80.0));
        assert!(!meets_threshold(79, 100, 80.0));
    }
}
