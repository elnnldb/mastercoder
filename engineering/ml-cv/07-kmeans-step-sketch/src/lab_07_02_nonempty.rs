//! Lab 07-02 — Recompute means; handle empty clusters
//!
//! **WHY:** Empty clusters break Lloyd updates; production code keeps prior centroid
//! or returns EmptyCluster based on policy.
//! **WORKED EXAMPLE:** Two points on centroid0 → cluster1 empty → keep prior or err.
//! **HARD MODE:** Wipe; rebuild recompute_centroids.

use crate::lab_07_01_nearest::{assign_all, KMeansErr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyPolicy {
    /// Keep the previous centroid for empty clusters.
    KeepPrior,
    /// Fail closed when any cluster has no members.
    Fail,
}

pub fn ok(cents: &[f64]) -> bool {
    !cents.is_empty()
}

pub fn recompute_centroids(
    points: &[Vec<f64>],
    labels: &[usize],
    prior: &[Vec<f64>],
    policy: EmptyPolicy,
) -> Result<Vec<Vec<f64>>, KMeansErr> {
    if points.is_empty() {
        return Err(KMeansErr::EmptyPoints);
    }
    if prior.is_empty() {
        return Err(KMeansErr::EmptyCentroids);
    }
    if points.len() != labels.len() {
        return Err(KMeansErr::DimMismatch);
    }
    let k = prior.len();
    let dim = prior[0].len();
    let mut sums = vec![vec![0.0; dim]; k];
    let mut counts = vec![0usize; k];
    for (p, &lab) in points.iter().zip(labels.iter()) {
        if lab >= k {
            return Err(KMeansErr::DimMismatch);
        }
        if p.len() != dim {
            return Err(KMeansErr::DimMismatch);
        }
        for (s, v) in sums[lab].iter_mut().zip(p.iter()) {
            *s += *v;
        }
        counts[lab] += 1;
    }
    let mut out = Vec::with_capacity(k);
    for i in 0..k {
        if counts[i] == 0 {
            match policy {
                EmptyPolicy::KeepPrior => out.push(prior[i].clone()),
                EmptyPolicy::Fail => return Err(KMeansErr::EmptyCluster),
            }
        } else {
            let c = counts[i] as f64;
            out.push(sums[i].iter().map(|s| s / c).collect());
        }
    }
    Ok(out)
}

pub fn kmeans_step(
    points: &[Vec<f64>],
    centroids: &[Vec<f64>],
    policy: EmptyPolicy,
) -> Result<(Vec<usize>, Vec<Vec<f64>>), KMeansErr> {
    let labels = assign_all(points, centroids)?;
    let next = recompute_centroids(points, &labels, centroids, policy)?;
    Ok((labels, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recompute_means() {
        let pts = [vec![0.0, 0.0], vec![2.0, 2.0], vec![8.0, 8.0]];
        let cents = [vec![0.0, 0.0], vec![9.0, 9.0]];
        let (labels, next) = kmeans_step(&pts, &cents, EmptyPolicy::Fail).unwrap();
        assert_eq!(labels, vec![0, 0, 1]);
        assert!((next[0][0] - 1.0).abs() < 1e-12);
        assert!((next[1][0] - 8.0).abs() < 1e-12);
        assert!(ok(&[1.0]));
        assert!(!ok(&[]));
    }

    #[test]
    fn empty_cluster_policies() {
        let pts = [vec![0.0], vec![0.1]];
        let cents = [vec![0.0], vec![100.0]];
        let labels = assign_all(&pts, &cents).unwrap();
        assert_eq!(labels, vec![0, 0]);
        assert_eq!(
            recompute_centroids(&pts, &labels, &cents, EmptyPolicy::Fail),
            Err(KMeansErr::EmptyCluster)
        );
        let kept = recompute_centroids(&pts, &labels, &cents, EmptyPolicy::KeepPrior).unwrap();
        assert_eq!(kept[1], vec![100.0]);
        assert!((kept[0][0] - 0.05).abs() < 1e-12);
    }
}
