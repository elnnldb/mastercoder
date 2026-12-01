//! Lab 11-02 — Batch eval gate on min mean F1
//!
//! **WHY:** CI must fail closed when aggregate F1 is below the release floor.
//! **WORKED EXAMPLE:** mean F1 0.9 with min 0.85 → pass; min 0.95 → FailBelowFloor.
//! **HARD MODE:** Wipe; rebuild EvalGate::check.

use crate::lab_11_01_mean::{mean_f1, EvalErr, FoldMetrics};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvalGate {
    pub min_mean_f1: f64,
    pub min_batch: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateErr {
    Eval(EvalErr),
    FailBelowFloor,
    BatchTooSmall,
}

pub fn batch_ok(n: usize) -> bool {
    n > 0
}

impl EvalGate {
    pub fn check(&self, folds: &[FoldMetrics]) -> Result<f64, GateErr> {
        if folds.len() < self.min_batch {
            return Err(GateErr::BatchTooSmall);
        }
        if !self.min_mean_f1.is_finite() || !(0.0..=1.0).contains(&self.min_mean_f1) {
            return Err(GateErr::Eval(EvalErr::OutOfRange));
        }
        let m = mean_f1(folds).map_err(GateErr::Eval)?;
        if m + 1e-12 < self.min_mean_f1 {
            return Err(GateErr::FailBelowFloor);
        }
        Ok(m)
    }
}

pub fn run_batch_gate(
    f1s: &[f64],
    min_mean_f1: f64,
) -> Result<f64, GateErr> {
    if !batch_ok(f1s.len()) {
        return Err(GateErr::BatchTooSmall);
    }
    let folds: Vec<FoldMetrics> = f1s
        .iter()
        .enumerate()
        .map(|(i, &f1)| FoldMetrics {
            name: format!("fold-{i}"),
            f1,
            precision: f1,
            recall: f1,
        })
        .collect();
    EvalGate {
        min_mean_f1,
        min_batch: 1,
    }
    .check(&folds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_passes_and_fails() {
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
        let gate = EvalGate {
            min_mean_f1: 0.85,
            min_batch: 2,
        };
        assert!((gate.check(&folds).unwrap() - 0.9).abs() < 1e-12);
        let strict = EvalGate {
            min_mean_f1: 0.95,
            min_batch: 2,
        };
        assert_eq!(strict.check(&folds), Err(GateErr::FailBelowFloor));
        assert!(batch_ok(1));
        assert!(!batch_ok(0));
    }

    #[test]
    fn batch_too_small() {
        let folds = [FoldMetrics {
            name: "a".into(),
            f1: 1.0,
            precision: 1.0,
            recall: 1.0,
        }];
        let gate = EvalGate {
            min_mean_f1: 0.5,
            min_batch: 2,
        };
        assert_eq!(gate.check(&folds), Err(GateErr::BatchTooSmall));
        assert!(run_batch_gate(&[0.9, 0.9], 0.85).is_ok());
        assert_eq!(run_batch_gate(&[], 0.5), Err(GateErr::BatchTooSmall));
    }
}
