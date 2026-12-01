//! Lab 05-02 — Threshold predict + batch MSE
//!
//! **WHY:** Training loops need MSE over a batch; empty batch must error.
//! **WORKED EXAMPLE:** preds [1,3] vs targets [1,1] → MSE=((0)^2+(2)^2)/2=2.
//! **HARD MODE:** Wipe; rebuild mse_batch + predict threshold.

use crate::lab_05_01_dot::{LinearErr, LinearModel};

pub fn predict(score: f64, thr: f64) -> bool {
    score >= thr
}

pub fn predict_labels(scores: &[f64], thr: f64) -> Vec<bool> {
    scores.iter().map(|&s| predict(s, thr)).collect()
}

pub fn mse_batch(preds: &[f64], targets: &[f64]) -> Result<f64, LinearErr> {
    if preds.is_empty() || targets.is_empty() {
        return Err(LinearErr::EmptyBatch);
    }
    if preds.len() != targets.len() {
        return Err(LinearErr::DimMismatch);
    }
    let mut sum = 0.0;
    for (p, t) in preds.iter().zip(targets.iter()) {
        let d = p - t;
        sum += d * d;
    }
    Ok(sum / preds.len() as f64)
}

pub fn model_mse(model: &LinearModel, xs: &[Vec<f64>], ys: &[f64]) -> Result<f64, LinearErr> {
    if xs.is_empty() || ys.is_empty() {
        return Err(LinearErr::EmptyBatch);
    }
    if xs.len() != ys.len() {
        return Err(LinearErr::DimMismatch);
    }
    let preds = model.predict_batch(xs)?;
    mse_batch(&preds, ys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_predict() {
        assert!(predict(0.6, 0.5));
        assert!(!predict(0.4, 0.5));
        assert_eq!(predict_labels(&[0.1, 0.9], 0.5), vec![false, true]);
    }

    #[test]
    fn mse_over_batch() {
        assert!((mse_batch(&[1.0, 3.0], &[1.0, 1.0]).unwrap() - 2.0).abs() < 1e-12);
        assert_eq!(mse_batch(&[], &[1.0]), Err(LinearErr::EmptyBatch));
        assert_eq!(
            mse_batch(&[1.0], &[1.0, 2.0]),
            Err(LinearErr::DimMismatch)
        );
    }

    #[test]
    fn model_mse_end_to_end() {
        let m = LinearModel::new(vec![1.0], 0.0).unwrap();
        // preds: 2, 4 vs targets 2, 2 → mse = (0+4)/2 = 2
        let mse = model_mse(&m, &[vec![2.0], vec![4.0]], &[2.0, 2.0]).unwrap();
        assert!((mse - 2.0).abs() < 1e-12);
        assert_eq!(model_mse(&m, &[], &[]), Err(LinearErr::EmptyBatch));
    }
}
