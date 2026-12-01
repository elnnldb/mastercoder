//! Lab 06-02 — Column-wise z-score + finite bounds check
//!
//! **WHY:** Feature matrices scale per column; constant columns need epsilon policy.
//! **WORKED EXAMPLE:** Two columns; constant column with eps becomes zeros.
//! **HARD MODE:** Wipe; rebuild scale_matrix + in_unit (finite bound helper).

use crate::lab_06_01_minmax::{fit_zscore_eps, transform, ScaleErr, ZScoreParams};

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnScalers {
    pub cols: Vec<ZScoreParams>,
}

pub fn fit_matrix(cols: &[Vec<f64>], epsilon: f64) -> Result<ColumnScalers, ScaleErr> {
    if cols.is_empty() {
        return Err(ScaleErr::Empty);
    }
    let mut out = Vec::with_capacity(cols.len());
    for c in cols {
        out.push(fit_zscore_eps(c, epsilon)?);
    }
    Ok(ColumnScalers { cols: out })
}

pub fn transform_matrix(
    cols: &[Vec<f64>],
    scalers: &ColumnScalers,
) -> Result<Vec<Vec<f64>>, ScaleErr> {
    if cols.len() != scalers.cols.len() {
        return Err(ScaleErr::Empty);
    }
    let mut out = Vec::with_capacity(cols.len());
    for (c, p) in cols.iter().zip(scalers.cols.iter()) {
        out.push(transform(c, *p)?);
    }
    Ok(out)
}

/// Soft bound check used by monitors (z typically in a wide finite range).
pub fn in_unit(v: f64) -> bool {
    (0.0..=1.0).contains(&v)
}

pub fn all_finite(xs: &[f64]) -> bool {
    xs.iter().all(|x| x.is_finite())
}

pub fn z_within(xs: &[f64], max_abs: f64) -> bool {
    xs.iter().all(|x| x.is_finite() && x.abs() <= max_abs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_wise_scale() {
        let cols = [vec![1.0, 2.0, 3.0], vec![10.0, 10.0, 10.0]];
        let s = fit_matrix(&cols, 1e-3).unwrap();
        let out = transform_matrix(&cols, &s).unwrap();
        assert!((out[0][0] + 1.0).abs() < 1e-12);
        assert!(out[1].iter().all(|z| z.abs() < 1e-12));
        assert!(in_unit(0.2));
        assert!(!in_unit(1.2));
    }

    #[test]
    fn rejects_empty_and_mismatch() {
        assert_eq!(fit_matrix(&[], 1e-6), Err(ScaleErr::Empty));
        let s = fit_matrix(&[vec![1.0, 2.0]], 0.0).unwrap();
        assert!(transform_matrix(&[vec![1.0], vec![2.0]], &s).is_err());
    }

    #[test]
    fn finite_helpers() {
        assert!(all_finite(&[1.0, -2.0]));
        assert!(!all_finite(&[f64::INFINITY]));
        assert!(z_within(&[-2.0, 2.0], 2.0));
        assert!(!z_within(&[-3.0], 2.0));
    }
}
