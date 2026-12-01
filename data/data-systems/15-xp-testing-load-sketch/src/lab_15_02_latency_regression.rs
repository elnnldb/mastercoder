//! Lab 15-02 — Latency regression gate
//!
//! **WHY:** CI can gate on latency regressions — catch death-by-a-thousand-cuts.
//! **WORKED EXAMPLE:** baseline p99=10; candidate 30 with 2x threshold → fail.
//! **HARD MODE:** Wipe; use absolute + relative thresholds; teach flaky perf tests.

fn percentile(samples: &[f64], p: f64) -> f64 {
    let mut xs = samples.to_vec();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let k = ((p / 100.0) * xs.len() as f64).ceil() as usize;
    xs[k.clamp(1, xs.len()) - 1]
}

pub fn regression(baseline: &[f64], candidate: &[f64], max_factor: f64) -> bool {
    percentile(candidate, 99.0) > percentile(baseline, 99.0) * max_factor
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regression_gate() {
        let base = [8.0, 9.0, 10.0, 10.0, 10.0];
        let good = [9.0, 9.0, 10.0, 11.0, 12.0];
        let bad = [9.0, 10.0, 20.0, 25.0, 30.0];
        assert!(!regression(&base, &good, 2.0));
        assert!(regression(&base, &bad, 2.0));
    }
}

