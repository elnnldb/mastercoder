//! Lab 12-02 — Rolling z-score anomaly
//!
//! **WHY:** Z-scores flag deviations vs recent baseline — simple OT anomaly detector.
//! **WORKED EXAMPLE:** stable series then spike → |z| high.
//! **HARD MODE:** Wipe; add EWMA; teach seasonality limits.

use std::collections::VecDeque;

pub struct RollingZ {
    window: usize,
    vals: VecDeque<f64>,
}

impl RollingZ {
    pub fn new(window: usize) -> Self {
        Self { window, vals: VecDeque::with_capacity(window) }
    }
    pub fn update(&mut self, x: f64) -> f64 {
        if self.vals.len() < 2 {
            self.vals.push_back(x);
            return 0.0;
        }
        let mean = self.vals.iter().sum::<f64>() / self.vals.len() as f64;
        let var = self.vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / self.vals.len() as f64;
        let std = var.sqrt().max(1e-9);
        let z = (x - mean) / std;
        if self.vals.len() == self.window {
            self.vals.pop_front();
        }
        self.vals.push_back(x);
        z
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn z() {
        let mut z = RollingZ::new(5);
        for v in [10.0, 10.0, 10.0, 10.0] {
            z.update(v);
        }
        assert!(z.update(10.0).abs() < 1.0);
        assert!(z.update(30.0) > 3.0);
    }
}

