//! Lab 06-01 — Z-score feature scaling (filename retained)
//!
//! **WHY:** Min-max alone is brittle; z-score needs mean/stdev with a zero-stdev policy.
//! **WORKED EXAMPLE:** xs=[1,2,3] → mean=2, stdev=√1 → z=[-1,0,1].
//! **HARD MODE:** Wipe; rebuild zscore with epsilon override for zero stdev.
//!
//! Note: module file is still `lab_06_01_minmax.rs` for API stability; logic is z-score.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZScoreParams {
    pub mean: f64,
    pub stdev: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleErr {
    Empty,
    ZeroStdev,
    NonFinite,
}

fn is_finite(x: f64) -> bool {
    x.is_finite()
}

pub fn fit_zscore(xs: &[f64]) -> Result<ZScoreParams, ScaleErr> {
    if xs.is_empty() {
        return Err(ScaleErr::Empty);
    }
    if xs.iter().any(|x| !is_finite(*x)) {
        return Err(ScaleErr::NonFinite);
    }
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    // Sample variance (Bessel): matches worked example [1,2,3] → stdev=1.
    let denom = if xs.len() > 1 { n - 1.0 } else { n };
    let var = xs
        .iter()
        .map(|x| {
            let d = x - mean;
            d * d
        })
        .sum::<f64>()
        / denom;
    let stdev = var.sqrt();
    if stdev == 0.0 {
        return Err(ScaleErr::ZeroStdev);
    }
    Ok(ZScoreParams { mean, stdev })
}

/// Fit z-score; if stdev==0 and epsilon>0, use epsilon as stdev.
pub fn fit_zscore_eps(xs: &[f64], epsilon: f64) -> Result<ZScoreParams, ScaleErr> {
    match fit_zscore(xs) {
        Ok(p) => Ok(p),
        Err(ScaleErr::ZeroStdev) if epsilon > 0.0 && is_finite(epsilon) => {
            let mean = xs.iter().sum::<f64>() / xs.len() as f64;
            Ok(ZScoreParams {
                mean,
                stdev: epsilon,
            })
        }
        Err(e) => Err(e),
    }
}

pub fn transform(xs: &[f64], p: ZScoreParams) -> Result<Vec<f64>, ScaleErr> {
    if !is_finite(p.mean) || !is_finite(p.stdev) || p.stdev == 0.0 {
        return Err(ScaleErr::ZeroStdev);
    }
    if xs.iter().any(|x| !is_finite(*x)) {
        return Err(ScaleErr::NonFinite);
    }
    Ok(xs.iter().map(|x| (x - p.mean) / p.stdev).collect())
}

/// Legacy name kept; now performs z-score of a single value given precomputed params.
pub fn scale(x: f64, mean: f64, stdev: f64) -> Option<f64> {
    if stdev == 0.0 || !is_finite(x) || !is_finite(mean) || !is_finite(stdev) {
        None
    } else {
        Some((x - mean) / stdev)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zscore_standard_case() {
        let xs = [1.0, 2.0, 3.0];
        let p = fit_zscore(&xs).unwrap();
        assert!((p.mean - 2.0).abs() < 1e-12);
        assert!((p.stdev - 1.0).abs() < 1e-12); // population stdev of [-1,0,1] var
        let z = transform(&xs, p).unwrap();
        assert!((z[0] + 1.0).abs() < 1e-12);
        assert!(z[1].abs() < 1e-12);
        assert!((z[2] - 1.0).abs() < 1e-12);
        assert_eq!(scale(5.0, 0.0, 10.0), Some(0.5));
    }

    #[test]
    fn zero_stdev_rejected_unless_epsilon() {
        assert_eq!(fit_zscore(&[2.0, 2.0, 2.0]), Err(ScaleErr::ZeroStdev));
        let p = fit_zscore_eps(&[2.0, 2.0, 2.0], 1e-6).unwrap();
        assert!((p.mean - 2.0).abs() < 1e-12);
        assert!((p.stdev - 1e-6).abs() < 1e-18);
        assert_eq!(fit_zscore_eps(&[2.0, 2.0], 0.0), Err(ScaleErr::ZeroStdev));
        assert_eq!(scale(1.0, 1.0, 0.0), None);
    }

    #[test]
    fn empty_and_nonfinite() {
        assert_eq!(fit_zscore(&[]), Err(ScaleErr::Empty));
        assert_eq!(fit_zscore(&[1.0, f64::NAN]), Err(ScaleErr::NonFinite));
    }
}
