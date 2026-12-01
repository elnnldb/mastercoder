//! Lab 15-01 — Frame timer
//!
//! **WHY:** Profiling hooks record section durations per frame.
//! **WORKED EXAMPLE:** Start/stop sections; sum ms.
//! **HARD MODE:** Wipe; rebuild timer.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct FrameTimer {
    sections: HashMap<String, f64>,
}

impl FrameTimer {
    pub fn record(&mut self, name: &str, ms: f64) {
        *self.sections.entry(name.to_string()).or_default() += ms;
    }

    pub fn get(&self, name: &str) -> f64 {
        self.sections.get(name).copied().unwrap_or(0.0)
    }

    pub fn total_ms(&self) -> f64 {
        self.sections.values().sum()
    }

    pub fn reset(&mut self) {
        self.sections.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_sections() {
        let mut t = FrameTimer::default();
        t.record("physics", 4.0);
        t.record("render", 8.0);
        t.record("physics", 1.0);
        assert!((t.get("physics") - 5.0).abs() < 1e-9);
        assert!((t.total_ms() - 13.0).abs() < 1e-9);
    }
}
