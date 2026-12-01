//! Lab 03-02 — Recall + aggregate PR report
//!
//! **WHY:** Release gates need a single report with precision, recall, F1 and
//! explicit Undefined status instead of NaN.
//! **WORKED EXAMPLE:** TP=3,FN=1 → recall=0.75; empty positives → Undefined.
//! **HARD MODE:** Wipe; rebuild PrReport::from_counts.

use crate::lab_03_01_precision::{ConfusionCounts, MetricErr};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrReport {
    pub precision: Option<f64>,
    pub recall: Option<f64>,
    pub f1: Option<f64>,
}

impl PrReport {
    pub fn from_counts(c: ConfusionCounts) -> Self {
        Self {
            precision: c.precision().ok(),
            recall: c.recall().ok(),
            f1: c.f1().ok(),
        }
    }

    pub fn gate_min_f1(&self, min_f1: f64) -> Result<(), MetricErr> {
        match self.f1 {
            Some(f) if f + 1e-12 >= min_f1 => Ok(()),
            Some(_) => Err(MetricErr::Undefined), // reuse: failed threshold treated as reject
            None => Err(MetricErr::Undefined),
        }
    }
}

pub fn recall(tp: f64, fn_: f64) -> Option<f64> {
    if tp < 0.0 || fn_ < 0.0 {
        return None;
    }
    ConfusionCounts {
        tp: tp as u64,
        fp: 0,
        fn_: fn_ as u64,
    }
    .recall()
    .ok()
}

/// Micro-average across binary one-vs-rest rows (sum TP/FP/FN then score).
pub fn micro_f1(rows: &[ConfusionCounts]) -> Result<f64, MetricErr> {
    if rows.is_empty() {
        return Err(MetricErr::Undefined);
    }
    let mut agg = ConfusionCounts {
        tp: 0,
        fp: 0,
        fn_: 0,
    };
    for r in rows {
        agg.tp += r.tp;
        agg.fp += r.fp;
        agg.fn_ += r.fn_;
    }
    agg.f1()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recall_basic() {
        assert_eq!(recall(3.0, 1.0), Some(0.75));
        assert_eq!(recall(0.0, 0.0), None);
        let report = PrReport::from_counts(ConfusionCounts::try_new(3, 1, 1));
        assert!((report.recall.unwrap() - 0.75).abs() < 1e-12);
        assert!(report.gate_min_f1(0.7).is_ok());
        assert!(report.gate_min_f1(0.9).is_err());
    }

    #[test]
    fn micro_f1_aggregates() {
        let rows = [
            ConfusionCounts::try_new(2, 0, 0),
            ConfusionCounts::try_new(1, 1, 1),
        ];
        // TP=3 FP=1 FN=1 → F1=0.75
        assert!((micro_f1(&rows).unwrap() - 0.75).abs() < 1e-12);
        assert_eq!(micro_f1(&[]), Err(MetricErr::Undefined));
    }

    #[test]
    fn undefined_report_fields() {
        let report = PrReport::from_counts(ConfusionCounts::try_new(0, 0, 0));
        assert!(report.precision.is_none());
        assert!(report.recall.is_none());
        assert!(report.f1.is_none());
        assert!(report.gate_min_f1(0.0).is_err());
    }
}
