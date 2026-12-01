//! Lab 14-01 — Latency histogram for SLO
//!
//! **WHY:** SLOs need distributions — counters alone cannot prove latency budgets.
//! **WORKED EXAMPLE:** observe samples; estimate p99 against budget.
//! **HARD MODE:** Wipe; use HDR histogram idea; teach bucket choice.

fn percentile(samples: &[f64], p: f64) -> f64 {
    let mut xs = samples.to_vec();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    if (p - 0.0).abs() < f64::EPSILON {
        return xs[0];
    }
    let k = ((p / 100.0) * xs.len() as f64).ceil() as usize;
    xs[k.clamp(1, xs.len()) - 1]
}

#[derive(Default)]
pub struct LatencyHistogram {
    pub samples: Vec<f64>,
}

impl LatencyHistogram {
    pub fn new() -> Self { Self::default() }
    pub fn observe(&mut self, ms: f64) { self.samples.push(ms); }
    pub fn p99(&self) -> f64 { percentile(&self.samples, 99.0) }
    pub fn meets_slo(&self, budget_ms: f64) -> bool { self.p99() <= budget_ms }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hist() {
        let mut h = LatencyHistogram::new();
        for x in [5.0, 6.0, 7.0, 8.0, 50.0] {
            h.observe(x);
        }
        assert!(h.meets_slo(60.0));
        assert!(!h.meets_slo(40.0));
    }
}

