//! Lab 14-02 — Reject high-cardinality explosion
//!
//! **WHY:** Series registry must refuse new keys past global cap.
//! **WORKED EXAMPLE:** SeriesRegistry with max_series.
//! **HARD MODE:** Wipe; rebuild registry reject.

use std::collections::HashSet;

#[derive(Debug)]
pub struct SeriesRegistry {
    pub max_series: usize,
    keys: HashSet<String>,
}

impl SeriesRegistry {
    pub fn new(max_series: usize) -> Self {
        Self {
            max_series,
            keys: HashSet::new(),
        }
    }

    pub fn register(&mut self, series_key: &str) -> Result<(), &'static str> {
        if self.keys.contains(series_key) {
            return Ok(());
        }
        if self.keys.len() >= self.max_series {
            return Err("cardinality cap exceeded");
        }
        self.keys.insert(series_key.to_string());
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_explosion() {
        let mut r = SeriesRegistry::new(2);
        assert!(r.register("m{a=\"1\"}").is_ok());
        assert!(r.register("m{a=\"2\"}").is_ok());
        assert!(r.register("m{a=\"3\"}").is_err());
        assert_eq!(r.len(), 2);
    }
}
