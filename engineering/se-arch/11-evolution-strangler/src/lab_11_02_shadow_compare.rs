//! Lab 11-02 — Shadow compare
//!
//! **WHY:** Shadow traffic compares old vs new without user impact.
//! **WORKED EXAMPLE:** mismatch counter when responses differ.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Default)]
pub struct ShadowRunner {
    pub mismatches: u64,
    pub samples: u64,
}

impl ShadowRunner {
    pub fn compare<T: PartialEq, F1, F2>(&mut self, primary: F1, shadow: F2) -> T
    where
        F1: FnOnce() -> T,
        F2: FnOnce() -> T,
    {
        let a = primary();
        let b = shadow();
        self.samples += 1;
        if a != b {
            self.mismatches += 1;
        }
        a
    }

    pub fn mismatch_rate(&self) -> f64 {
        if self.samples == 0 {
            0.0
        } else {
            self.mismatches as f64 / self.samples as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow() {
        let mut s = ShadowRunner::default();
        assert_eq!(s.compare(|| 1, || 1), 1);
        assert_eq!(s.compare(|| 1, || 2), 1);
        assert_eq!(s.mismatches, 1);
        assert_eq!(s.samples, 2);
        assert!((s.mismatch_rate() - 0.5).abs() < 1e-9);
    }
}
