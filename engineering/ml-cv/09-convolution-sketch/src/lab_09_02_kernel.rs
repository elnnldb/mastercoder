//! Lab 09-02 — Kernel size / shape validation
//!
//! **WHY:** Conv labs pin 3x3; wrong length must fail before touching pixels.
//! **WORKED EXAMPLE:** flat len 9 → ok reshape; len 8 → BadKernel.
//! **HARD MODE:** Wipe; rebuild parse_kernel3 + k_ok.

use crate::lab_09_01_conv1d::{conv2d_same3, ConvErr, GrayImage};

pub fn k_ok(k: &[f64]) -> bool {
    k.len() == 9 && k.iter().all(|v| v.is_finite())
}

pub fn parse_kernel3(flat: &[f64]) -> Result<[[f64; 3]; 3], ConvErr> {
    if !k_ok(flat) {
        return Err(ConvErr::BadKernel);
    }
    let mut k = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            k[r][c] = flat[r * 3 + c];
        }
    }
    Ok(k)
}

pub fn kernel_sum(k: &[[f64; 3]; 3]) -> f64 {
    k.iter().flatten().sum()
}

pub fn apply_flat_kernel(img: &GrayImage, flat: &[f64]) -> Result<GrayImage, ConvErr> {
    let k = parse_kernel3(flat)?;
    conv2d_same3(img, &k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_apply() {
        assert!(k_ok(&[1.0; 9]));
        assert!(!k_ok(&[1.0]));
        let k = parse_kernel3(&[0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
        assert!((kernel_sum(&k) - 1.0).abs() < 1e-12);
        let img = GrayImage::try_new(2, 2, vec![2.0, 0.0, 0.0, 0.0]).unwrap();
        let out = apply_flat_kernel(
            &img,
            &[0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        )
        .unwrap();
        assert!((out.data[0] - 2.0).abs() < 1e-12);
    }

    #[test]
    fn reject_bad_kernel() {
        assert_eq!(parse_kernel3(&[1.0; 8]), Err(ConvErr::BadKernel));
        assert_eq!(
            parse_kernel3(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, f64::NAN]),
            Err(ConvErr::BadKernel)
        );
        assert!(!k_ok(&[]));
    }
}
