//! Lab 07-01 — K-means assignment by L2 nearest centroid
//!
//! **WHY:** Assignment must use multi-dim L2; empty centroid lists fail closed.
//! **WORKED EXAMPLE:** x=[2,2] vs centroids [[0,0],[2,2],[5,5]] → cluster 1.
//! **HARD MODE:** Wipe; rebuild assign_nearest + l2_sq.

#[derive(Debug, Clone, PartialEq)]
pub struct Point(pub Vec<f64>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KMeansErr {
    EmptyPoints,
    EmptyCentroids,
    DimMismatch,
    EmptyCluster,
}

pub fn l2_sq(a: &[f64], b: &[f64]) -> Result<f64, KMeansErr> {
    if a.len() != b.len() {
        return Err(KMeansErr::DimMismatch);
    }
    Ok(a.iter().zip(b.iter()).map(|(x, y)| {
        let d = x - y;
        d * d
    }).sum())
}

pub fn nearest(x: &[f64], centroids: &[Vec<f64>]) -> Result<usize, KMeansErr> {
    if centroids.is_empty() {
        return Err(KMeansErr::EmptyCentroids);
    }
    let mut best_i = 0usize;
    let mut best_d = l2_sq(x, &centroids[0])?;
    for (i, c) in centroids.iter().enumerate().skip(1) {
        let d = l2_sq(x, c)?;
        if d < best_d {
            best_d = d;
            best_i = i;
        }
    }
    Ok(best_i)
}

/// 1-D façade retained for older tests (scalar distance).
pub fn nearest_1d(x: f64, cents: &[f64]) -> Option<usize> {
    if cents.is_empty() {
        return None;
    }
    cents
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (x - **a)
                .abs()
                .partial_cmp(&(x - **b).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
}

pub fn assign_all(points: &[Vec<f64>], centroids: &[Vec<f64>]) -> Result<Vec<usize>, KMeansErr> {
    if points.is_empty() {
        return Err(KMeansErr::EmptyPoints);
    }
    points.iter().map(|p| nearest(p, centroids)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_l2() {
        let cents = [vec![0.0, 0.0], vec![2.0, 2.0], vec![5.0, 5.0]];
        assert_eq!(nearest(&[2.0, 2.0], &cents).unwrap(), 1);
        assert_eq!(nearest(&[0.1, 0.0], &cents).unwrap(), 0);
        assert_eq!(nearest_1d(2.1, &[0.0, 2.0, 5.0]), Some(1));
    }

    #[test]
    fn empty_and_dim_errors() {
        assert_eq!(nearest(&[1.0], &[]), Err(KMeansErr::EmptyCentroids));
        assert_eq!(
            nearest(&[1.0, 2.0], &[vec![0.0]]),
            Err(KMeansErr::DimMismatch)
        );
        assert_eq!(nearest_1d(1.0, &[]), None);
        assert_eq!(assign_all(&[], &[vec![0.0]]), Err(KMeansErr::EmptyPoints));
    }

    #[test]
    fn assign_all_labels() {
        let pts = [vec![0.0, 0.0], vec![10.0, 10.0]];
        let cents = [vec![0.0, 0.0], vec![9.0, 9.0]];
        assert_eq!(assign_all(&pts, &cents).unwrap(), vec![0, 1]);
    }
}
