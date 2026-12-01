//! Lab 00-02 — Throughput & Little's law sketch
//!
//! **WHY:** Capacity planning fails when concurrency and latency are ignored. L ≈ λ · W.
//! **WORKED EXAMPLE:** λ=100 rps, W=0.05s → L≈5.
//! **HARD MODE:** Wipe; derive L from measured rate and latency; explain saturation.

pub fn littles_law(arrival_rate: f64, avg_latency_s: f64) -> f64 {
    assert!(arrival_rate >= 0.0 && avg_latency_s >= 0.0, "negative inputs");
    arrival_rate * avg_latency_s
}

pub fn fits_capacity(arrival_rate: f64, avg_latency_s: f64, max_inflight: i32) -> bool {
    littles_law(arrival_rate, avg_latency_s) <= f64::from(max_inflight)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn littles() {
        assert_eq!(littles_law(100.0, 0.05), 5.0);
    }
    #[test]
    fn capacity() {
        assert!(fits_capacity(100.0, 0.05, 8));
        assert!(!fits_capacity(100.0, 0.2, 8));
    }
}
