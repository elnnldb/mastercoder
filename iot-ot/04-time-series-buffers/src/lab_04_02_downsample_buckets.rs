//! Lab 04-02 — Downsample into buckets
//!
//! **WHY:** Downsampling trades resolution for retention — avg per bucket.
//! **WORKED EXAMPLE:** points in 10s buckets → one avg each.
//! **HARD MODE:** Wipe; add max/min; teach antifragile retention tiers.

use std::collections::BTreeMap;

pub fn downsample_avg(points: &[(i64, f64)], bucket_s: i64) -> Vec<(i64, f64)> {
    let mut buckets: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for &(ts, v) in points {
        let b = (ts / bucket_s) * bucket_s;
        buckets.entry(b).or_default().push(v);
    }
    buckets
        .into_iter()
        .map(|(b, vs)| (b, vs.iter().sum::<f64>() / vs.len() as f64))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn downsample() {
        let pts = [(0, 1.0), (5, 3.0), (10, 10.0)];
        assert_eq!(downsample_avg(&pts, 10), vec![(0, 2.0), (10, 10.0)]);
    }
}

