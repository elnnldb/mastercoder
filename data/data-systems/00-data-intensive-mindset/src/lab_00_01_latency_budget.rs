//! Lab 00-01 — Latency budget & percentiles
//!
//! **WHY:** p50 looks fine while p99 burns the SLO. Percentiles beat averages.
//! **WORKED EXAMPLE:** samples [10,20,30,40,100] → p50=30, p99≈100.
//! **HARD MODE:** Wipe; rebuild percentile estimator; teach why average hides tail latency.

pub fn percentile(samples: &[f64], p: f64) -> f64 {
    assert!(!samples.is_empty(), "empty samples");
    assert!((0.0..=100.0).contains(&p), "p out of range");
    let mut xs = samples.to_vec();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    if (p - 0.0).abs() < f64::EPSILON {
        return xs[0];
    }
    let k = ((p / 100.0) * xs.len() as f64).ceil() as usize;
    let k = k.clamp(1, xs.len());
    xs[k - 1]
}

pub fn within_slo(samples: &[f64], p99_budget_ms: f64) -> bool {
    percentile(samples, 99.0) <= p99_budget_ms
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percentile_basic() {
        let s = [10.0, 20.0, 30.0, 40.0, 100.0];
        assert_eq!(percentile(&s, 50.0), 30.0);
        assert_eq!(percentile(&s, 99.0), 100.0);
        assert_eq!(percentile(&s, 0.0), 10.0);
    }
    #[test]
    fn slo_gate() {
        assert!(within_slo(&[10.0, 12.0, 15.0, 18.0, 20.0], 25.0));
        assert!(!within_slo(&[10.0, 12.0, 15.0, 18.0, 80.0], 25.0));
    }
}
