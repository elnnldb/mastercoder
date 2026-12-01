//! Lab 05-01 — Linear model: dot product + bias
//!
//! **WHY:** Scorers must reject dim mismatch instead of truncating silently.
//! **WORKED EXAMPLE:** w=[1,2], x=[3,4], b=1 → 1*3+2*4+1=12.
//! **HARD MODE:** Wipe; rebuild LinearModel::score.

#[derive(Debug, Clone, PartialEq)]
pub struct LinearModel {
    pub weights: Vec<f64>,
    pub bias: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinearErr {
    DimMismatch,
    EmptyWeights,
    EmptyBatch,
}

impl LinearModel {
    pub fn new(weights: Vec<f64>, bias: f64) -> Result<Self, LinearErr> {
        if weights.is_empty() {
            return Err(LinearErr::EmptyWeights);
        }
        Ok(Self { weights, bias })
    }

    pub fn score(&self, x: &[f64]) -> Result<f64, LinearErr> {
        if x.len() != self.weights.len() {
            return Err(LinearErr::DimMismatch);
        }
        let mut s = self.bias;
        for (w, xi) in self.weights.iter().zip(x.iter()) {
            s += w * xi;
        }
        Ok(s)
    }

    pub fn predict_batch(&self, xs: &[Vec<f64>]) -> Result<Vec<f64>, LinearErr> {
        if xs.is_empty() {
            return Err(LinearErr::EmptyBatch);
        }
        xs.iter().map(|x| self.score(x)).collect()
    }
}

pub fn score(w: &[f64], x: &[f64], b: f64) -> Option<f64> {
    LinearModel::new(w.to_vec(), b).ok()?.score(x).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_plus_bias() {
        let m = LinearModel::new(vec![1.0, 2.0], 1.0).unwrap();
        assert!((m.score(&[3.0, 4.0]).unwrap() - 12.0).abs() < 1e-12);
        assert_eq!(score(&[1.0, 2.0], &[3.0, 4.0], 1.0), Some(12.0));
    }

    #[test]
    fn dim_mismatch_and_empty() {
        let m = LinearModel::new(vec![1.0, 2.0], 0.0).unwrap();
        assert_eq!(m.score(&[1.0]), Err(LinearErr::DimMismatch));
        assert_eq!(LinearModel::new(vec![], 0.0), Err(LinearErr::EmptyWeights));
        assert_eq!(score(&[1.0], &[1.0, 2.0], 0.0), None);
    }

    #[test]
    fn batch_scores() {
        let m = LinearModel::new(vec![1.0, -1.0], 0.5).unwrap();
        let out = m
            .predict_batch(&[vec![2.0, 1.0], vec![0.0, 0.0]])
            .unwrap();
        assert!((out[0] - 1.5).abs() < 1e-12);
        assert!((out[1] - 0.5).abs() < 1e-12);
        assert_eq!(m.predict_batch(&[]), Err(LinearErr::EmptyBatch));
    }
}
