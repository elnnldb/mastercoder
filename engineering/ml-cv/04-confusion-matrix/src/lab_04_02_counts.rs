//! Lab 04-02 — Per-class recall from confusion matrix
//!
//! **WHY:** Overall accuracy hides dead classes; per-class recall must surface them.
//! **WORKED EXAMPLE:** Row sum zero → Undefined for that class; else TP/row_sum.
//! **HARD MODE:** Wipe; rebuild per_class_recall + total façade.

use crate::lab_04_01_accuracy::{CmErr, ConfusionMatrix};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecallErr {
    EmptyClass,
    BadClass,
    Matrix(CmErr),
}

pub fn per_class_recall(m: &ConfusionMatrix, class: usize) -> Result<f64, RecallErr> {
    if class >= m.n_classes {
        return Err(RecallErr::BadClass);
    }
    let mut row = 0u64;
    let mut tp = 0u64;
    for pred in 0..m.n_classes {
        let v = m.counts[class * m.n_classes + pred];
        row += v;
        if pred == class {
            tp = v;
        }
    }
    if row == 0 {
        return Err(RecallErr::EmptyClass);
    }
    Ok(tp as f64 / row as f64)
}

pub fn all_class_recalls(m: &ConfusionMatrix) -> Result<Vec<Option<f64>>, CmErr> {
    if m.n_classes == 0 {
        return Err(CmErr::BadSize);
    }
    let mut out = Vec::with_capacity(m.n_classes);
    for c in 0..m.n_classes {
        out.push(per_class_recall(m, c).ok());
    }
    Ok(out)
}

pub fn total(tp: u64, tn: u64, fp: u64, fn_: u64) -> u64 {
    tp + tn + fp + fn_
}

pub fn macro_recall(m: &ConfusionMatrix) -> Result<f64, RecallErr> {
    let mut sum = 0.0;
    let mut n = 0usize;
    for c in 0..m.n_classes {
        match per_class_recall(m, c) {
            Ok(r) => {
                sum += r;
                n += 1;
            }
            Err(RecallErr::EmptyClass) => {}
            Err(e) => return Err(e),
        }
    }
    if n == 0 {
        return Err(RecallErr::EmptyClass);
    }
    Ok(sum / n as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_class_recall_values() {
        let mut m = ConfusionMatrix::new(2).unwrap();
        // class0: 3 correct, 1 to class1 → recall 0.75
        for _ in 0..3 {
            m.update(0, 0).unwrap();
        }
        m.update(0, 1).unwrap();
        // class1: 2 correct, 2 to class0 → recall 0.5
        for _ in 0..2 {
            m.update(1, 1).unwrap();
        }
        for _ in 0..2 {
            m.update(1, 0).unwrap();
        }
        assert!((per_class_recall(&m, 0).unwrap() - 0.75).abs() < 1e-12);
        assert!((per_class_recall(&m, 1).unwrap() - 0.5).abs() < 1e-12);
        assert!((macro_recall(&m).unwrap() - 0.625).abs() < 1e-12);
        assert_eq!(total(1, 1, 1, 1), 4);
    }

    #[test]
    fn empty_class_and_bad_index() {
        let mut m = ConfusionMatrix::new(3).unwrap();
        m.update(0, 0).unwrap();
        assert_eq!(per_class_recall(&m, 2), Err(RecallErr::EmptyClass));
        assert_eq!(per_class_recall(&m, 9), Err(RecallErr::BadClass));
        let recalls = all_class_recalls(&m).unwrap();
        assert_eq!(recalls[0], Some(1.0));
        assert!(recalls[1].is_none());
    }
}
