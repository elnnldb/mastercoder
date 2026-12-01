//! Lab 10-01 — Micro-batch window
//!
//! **WHY:** Micro-batches trade latency for throughput — windows group events.
//! **WORKED EXAMPLE:** events with size 2 → batches [[e0,e1],[e2]].
//! **HARD MODE:** Wipe; add time windows; teach watermarking.

pub fn microbatch<T: Clone>(events: &[T], size: usize) -> Vec<Vec<T>> {
    assert!(size >= 1, "size");
    events.chunks(size).map(|c| c.to_vec()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn microbatch_test() {
        assert_eq!(microbatch(&[1, 2, 3], 2), vec![vec![1, 2], vec![3]]);
    }
}

