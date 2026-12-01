//! Lab 08-02 — Testing pyramid counts
//!
//! **WHY:** Too many E2E tests = slow red CI. Keep unit-heavy ratios.
//! **WORKED EXAMPLE:** score suite balance; flag inverted pyramids.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone, Copy)]
pub struct SuiteCounts {
    pub unit: u32,
    pub integration: u32,
    pub e2e: u32,
}

impl SuiteCounts {
    pub fn total(self) -> u32 {
        self.unit + self.integration + self.e2e
    }
}

pub fn unit_ratio(s: SuiteCounts) -> f64 {
    if s.total() == 0 { 0.0 } else { s.unit as f64 / s.total() as f64 }
}

pub fn is_healthy(s: SuiteCounts, min_unit_ratio: f64, max_e2e_ratio: f64) -> bool {
    if s.total() == 0 {
        return false;
    }
    unit_ratio(s) >= min_unit_ratio && (s.e2e as f64 / s.total() as f64) <= max_e2e_ratio
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn healthy() {
        let s = SuiteCounts { unit: 80, integration: 15, e2e: 5 };
        assert!(is_healthy(s, 0.7, 0.1));
        assert!((unit_ratio(s) - 0.8).abs() < 1e-9);
    }

    #[test]
    fn inverted() {
        let s = SuiteCounts { unit: 10, integration: 20, e2e: 70 };
        assert!(!is_healthy(s, 0.7, 0.1));
    }
}
