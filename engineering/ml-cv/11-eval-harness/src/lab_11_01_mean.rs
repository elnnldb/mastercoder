//! Lab 11-01 — Aggregate eval metrics (mean F1)
//!
//! **WHY:** Release gates average fold metrics; empty suites must not report 0.0.
//! **WORKED EXAMPLE:** F1s [0.8, 1.0] → mean 0.9; empty → Empty.
//! **HARD MODE:** Wipe; rebuild mean + MetricSuite.

#[derive(Debug, Clone, PartialEq)]
pub struct FoldMetrics {
    pub name: String,
    pub f1: f64,
    pub precision: f64,
    pub recall: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalErr {
    Empty,
    NonFinite,
    OutOfRange,
}

fn check_unit(x: f64) -> Result<f64, EvalErr> {
    if !x.is_finite() {
        return Err(EvalErr::NonFinite);
    }
    if !(0.0..=1.0).contains(&x) {
        return Err(EvalErr::OutOfRange);
    }
    Ok(x)
}

pub fn mean(xs: &[f64]) -> Result<f64, EvalErr> {
    if xs.is_empty() {
        return Err(EvalErr::Empty);
    }
    if xs.iter().any(|x| !x.is_finite()) {
        return Err(EvalErr::NonFinite);
    }
    Ok(xs.iter().sum::<f64>() / xs.len() as f64)
}

pub fn mean_f1(folds: &[FoldMetrics]) -> Result<f64, EvalErr> {
    if folds.is_empty() {
        return Err(EvalErr::Empty);
    }
    let mut vals = Vec::with_capacity(folds.len());
    for f in folds {
        vals.push(check_unit(f.f1)?);
        check_unit(f.precision)?;
        check_unit(f.recall)?;
    }
    mean(&vals)
}

/// Option façade matching older signature.
pub fn mean_opt(xs: &[f64]) -> Option<f64> {
    mean(xs).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_basic() {
        assert!((mean(&[1.0, 3.0]).unwrap() - 2.0).abs() < 1e-12);
        assert_eq!(mean_opt(&[1.0, 3.0]), Some(2.0));
        assert_eq!(mean(&[]), Err(EvalErr::Empty));
        assert_eq!(mean(&[1.0, f64::NAN]), Err(EvalErr::NonFinite));
    }

    #[test]
    fn mean_f1_from_folds() {
        let folds = [
            FoldMetrics {
                name: "a".into(),
                f1: 0.8,
                precision: 0.8,
                recall: 0.8,
            },
            FoldMetrics {
                name: "b".into(),
                f1: 1.0,
                precision: 1.0,
                recall: 1.0,
            },
        ];
        assert!((mean_f1(&folds).unwrap() - 0.9).abs() < 1e-12);
    }

    #[test]
    fn rejects_out_of_range_f1() {
        let folds = [FoldMetrics {
            name: "bad".into(),
            f1: 1.2,
            precision: 0.5,
            recall: 0.5,
        }];
        assert_eq!(mean_f1(&folds), Err(EvalErr::OutOfRange));
    }
}
