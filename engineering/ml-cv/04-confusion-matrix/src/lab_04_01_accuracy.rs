//! Lab 04-01 — NxN confusion matrix update + accuracy
//!
//! **WHY:** Multi-class eval needs a dense matrix; accuracy is trace/total.
//! **WORKED EXAMPLE:** 2x2 with [[4,1],[2,3]] → accuracy=0.7.
//! **HARD MODE:** Wipe; rebuild ConfusionMatrix::update + accuracy.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfusionMatrix {
    pub n_classes: usize,
    /// Row-major: counts[true * n + pred]
    pub counts: Vec<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmErr {
    BadSize,
    OutOfBounds,
    Empty,
}

impl ConfusionMatrix {
    pub fn new(n_classes: usize) -> Result<Self, CmErr> {
        if n_classes == 0 {
            return Err(CmErr::BadSize);
        }
        Ok(Self {
            n_classes,
            counts: vec![0; n_classes * n_classes],
        })
    }

    pub fn update(&mut self, truth: usize, pred: usize) -> Result<(), CmErr> {
        if truth >= self.n_classes || pred >= self.n_classes {
            return Err(CmErr::OutOfBounds);
        }
        self.counts[truth * self.n_classes + pred] += 1;
        Ok(())
    }

    pub fn total(&self) -> u64 {
        self.counts.iter().sum()
    }

    pub fn accuracy(&self) -> Result<f64, CmErr> {
        let tot = self.total();
        if tot == 0 {
            return Err(CmErr::Empty);
        }
        let mut correct = 0u64;
        for i in 0..self.n_classes {
            correct += self.counts[i * self.n_classes + i];
        }
        Ok(correct as f64 / tot as f64)
    }
}

/// Binary façade kept for older call sites.
pub fn accuracy(tp: u64, tn: u64, fp: u64, fn_: u64) -> Option<f64> {
    let mut m = ConfusionMatrix::new(2).ok()?;
    // truth0 pred0 = tn, truth0 pred1 = fp, truth1 pred0 = fn, truth1 pred1 = tp
    m.counts[0] = tn;
    m.counts[1] = fp;
    m.counts[2] = fn_;
    m.counts[3] = tp;
    m.accuracy().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_and_accuracy() {
        let mut m = ConfusionMatrix::new(2).unwrap();
        for _ in 0..4 {
            m.update(1, 1).unwrap();
        } // tp
        for _ in 0..3 {
            m.update(0, 0).unwrap();
        } // tn
        m.update(0, 1).unwrap(); // fp
        for _ in 0..2 {
            m.update(1, 0).unwrap();
        } // fn
        assert!((m.accuracy().unwrap() - 0.7).abs() < 1e-12);
        assert_eq!(accuracy(4, 3, 1, 2), Some(0.7));
    }

    #[test]
    fn oob_and_empty() {
        let mut m = ConfusionMatrix::new(3).unwrap();
        assert_eq!(m.update(0, 3), Err(CmErr::OutOfBounds));
        assert_eq!(m.accuracy(), Err(CmErr::Empty));
        assert_eq!(ConfusionMatrix::new(0), Err(CmErr::BadSize));
    }

    #[test]
    fn multiclass_perfect() {
        let mut m = ConfusionMatrix::new(3).unwrap();
        m.update(0, 0).unwrap();
        m.update(1, 1).unwrap();
        m.update(2, 2).unwrap();
        assert!((m.accuracy().unwrap() - 1.0).abs() < 1e-12);
    }
}
