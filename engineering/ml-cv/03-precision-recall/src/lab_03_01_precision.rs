//! Lab 03-01 — Precision / F1 from TP, FP, FN
//!
//! **WHY:** Eval gates must be div-by-zero safe; undefined precision is not `0.0`.
//! **WORKED EXAMPLE:** TP=3,FP=1 → precision=0.75; TP=FP=0 → Undefined.
//! **HARD MODE:** Wipe; rebuild ConfusionCounts + precision/f1.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfusionCounts {
    pub tp: u64,
    pub fp: u64,
    pub fn_: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricErr {
    Undefined,
    NegativeInput,
}

impl ConfusionCounts {
    pub fn try_new(tp: u64, fp: u64, fn_: u64) -> Self {
        Self { tp, fp, fn_ }
    }

    pub fn precision(&self) -> Result<f64, MetricErr> {
        let d = self.tp + self.fp;
        if d == 0 {
            return Err(MetricErr::Undefined);
        }
        Ok(self.tp as f64 / d as f64)
    }

    pub fn recall(&self) -> Result<f64, MetricErr> {
        let d = self.tp + self.fn_;
        if d == 0 {
            return Err(MetricErr::Undefined);
        }
        Ok(self.tp as f64 / d as f64)
    }

    pub fn f1(&self) -> Result<f64, MetricErr> {
        let p = self.precision()?;
        let r = self.recall()?;
        let d = p + r;
        if d == 0.0 {
            return Err(MetricErr::Undefined);
        }
        Ok(2.0 * p * r / d)
    }
}

pub fn precision(tp: f64, fp: f64) -> Option<f64> {
    if tp < 0.0 || fp < 0.0 {
        return None;
    }
    ConfusionCounts {
        tp: tp as u64,
        fp: fp as u64,
        fn_: 0,
    }
    .precision()
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precision_and_f1() {
        let c = ConfusionCounts::try_new(3, 1, 1);
        assert!((c.precision().unwrap() - 0.75).abs() < 1e-12);
        assert!((c.recall().unwrap() - 0.75).abs() < 1e-12);
        assert!((c.f1().unwrap() - 0.75).abs() < 1e-12);
        assert_eq!(precision(3.0, 1.0), Some(0.75));
    }

    #[test]
    fn div_by_zero_safe() {
        let none = ConfusionCounts::try_new(0, 0, 5);
        assert_eq!(none.precision(), Err(MetricErr::Undefined));
        assert!(none.recall().is_ok());
        assert_eq!(none.f1(), Err(MetricErr::Undefined));
        assert_eq!(precision(0.0, 0.0), None);
    }

    #[test]
    fn perfect_and_zero_recall() {
        let perfect = ConfusionCounts::try_new(10, 0, 0);
        assert!((perfect.f1().unwrap() - 1.0).abs() < 1e-12);
        let no_pos = ConfusionCounts::try_new(0, 4, 0);
        assert_eq!(no_pos.recall(), Err(MetricErr::Undefined));
    }
}
