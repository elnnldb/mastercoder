//! Lab 19-03 — Histogram façade
//!
//! # Learn the hard way
//!
//! Histograms need count + sum for averages, and fixed buckets for latency
//! shapes. Values land in the first bucket whose bound is >= observation
//! (or "+Inf").

use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq)]
pub struct HistogramSnapshot {
    pub count: u64,
    pub sum: f64,
    /// Parallel to bucket bounds; last entry is +Inf overflow.
    pub bucket_counts: Vec<u64>,
}

pub struct Histogram {
    bounds: Vec<f64>,
    inner: Arc<Mutex<State>>,
}

struct State {
    count: u64,
    sum: f64,
    bucket_counts: Vec<u64>,
}

impl Histogram {
    /// `bounds` must be strictly ascending positive finite values.
    pub fn new(bounds: Vec<f64>) -> Self {
        let n = bounds.len() + 1; // +Inf bucket
        Self {
            bounds,
            inner: Arc::new(Mutex::new(State {
                count: 0,
                sum: 0.0,
                bucket_counts: vec![0; n],
            })),
        }
    }

    pub fn record(&self, value: f64) {
        let mut g = self.inner.lock().expect("hist lock");
        g.count += 1;
        g.sum += value;
        let idx = self
            .bounds
            .iter()
            .position(|&b| value <= b)
            .unwrap_or(self.bounds.len());
        g.bucket_counts[idx] += 1;
    }

    pub fn snapshot(&self) -> HistogramSnapshot {
        let g = self.inner.lock().expect("hist lock");
        HistogramSnapshot {
            count: g.count,
            sum: g.sum,
            bucket_counts: g.bucket_counts.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_count_sum() {
        let h = Histogram::new(vec![10.0, 50.0, 100.0]);
        h.record(5.0);
        h.record(10.0);
        h.record(75.0);
        h.record(200.0);
        let s = h.snapshot();
        assert_eq!(s.count, 4);
        assert!((s.sum - 290.0).abs() < f64::EPSILON);
        // <=10, <=50, <=100, +Inf
        assert_eq!(s.bucket_counts, vec![2, 0, 1, 1]);
    }
}
