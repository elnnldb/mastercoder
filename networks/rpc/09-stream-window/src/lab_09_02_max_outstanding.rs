//! Lab 09-02 — Max outstanding stream messages
//!
//! **WHY:** Peer window alone does not protect local CPU/memory.
//! **WORKED EXAMPLE:** Cap outstanding independently; refuse enqueue at limit.
//! **HARD MODE:** Wipe; rebuild outstanding gate + utilization.
//! Host façade — streaming backpressure without a live gRPC stack.

/// Returns true when another stream message may be enqueued locally.
pub fn can_enqueue(outstanding: u32, max_outstanding: u32) -> bool {
    max_outstanding > 0 && outstanding < max_outstanding
}

/// Utilization in basis points (0..=10_000); saturates if misconfigured.
pub fn utilization_bps(outstanding: u32, max_outstanding: u32) -> u32 {
    if max_outstanding == 0 {
        return 10_000;
    }
    let num = (outstanding as u64).saturating_mul(10_000);
    (num / max_outstanding as u64).min(10_000) as u32
}

/// Near capacity when utilization ≥ watermark (e.g. 8000 = 80%).
pub fn near_capacity(outstanding: u32, max_outstanding: u32, watermark_bps: u32) -> bool {
    utilization_bps(outstanding, max_outstanding) >= watermark_bps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_cap() {
        assert!(can_enqueue(0, 8));
        assert!(can_enqueue(7, 8));
        assert!(!can_enqueue(8, 8));
        assert!(!can_enqueue(0, 0));
    }

    #[test]
    fn utilization_and_watermark() {
        assert_eq!(utilization_bps(4, 8), 5000);
        assert_eq!(utilization_bps(0, 0), 10_000);
        assert!(near_capacity(8, 10, 8000));
        assert!(!near_capacity(7, 10, 8000));
    }
}
