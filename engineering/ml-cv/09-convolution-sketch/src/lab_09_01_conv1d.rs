//! Lab 09-01 — 3x3 same-pad grayscale convolution (filename retained)
//!
//! **WHY:** Edge pixels need zero same-padding; kernel must be exactly 3x3.
//! **WORKED EXAMPLE:** Identity-ish center kernel preserves interior; corners pad 0.
//! **HARD MODE:** Wipe; rebuild conv2d_same3 + sample with OOB→0.
//!
//! Note: file remains `lab_09_01_conv1d.rs` for module path stability.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvErr {
    BadKernel,
    BadImage,
    DimMismatch,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GrayImage {
    pub width: usize,
    pub height: usize,
    pub data: Vec<f64>, // row-major
}

impl GrayImage {
    pub fn try_new(width: usize, height: usize, data: Vec<f64>) -> Result<Self, ConvErr> {
        if width == 0 || height == 0 {
            return Err(ConvErr::BadImage);
        }
        if data.len() != width * height {
            return Err(ConvErr::DimMismatch);
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    fn sample(&self, row: isize, col: isize) -> f64 {
        if row < 0 || col < 0 {
            return 0.0;
        }
        let r = row as usize;
        let c = col as usize;
        if r >= self.height || c >= self.width {
            return 0.0;
        }
        self.data[r * self.width + c]
    }
}

/// 3x3 same-pad convolution: out[y,x] = sum_{dy,dx} k[dy][dx] * in[y+dy-1][x+dx-1]
pub fn conv2d_same3(img: &GrayImage, kernel: &[[f64; 3]; 3]) -> Result<GrayImage, ConvErr> {
    let mut out = vec![0.0; img.width * img.height];
    for y in 0..img.height {
        for x in 0..img.width {
            let mut acc = 0.0;
            for dy in 0..3 {
                for dx in 0..3 {
                    let sy = y as isize + dy as isize - 1;
                    let sx = x as isize + dx as isize - 1;
                    acc += kernel[dy][dx] * img.sample(sy, sx);
                }
            }
            out[y * img.width + x] = acc;
        }
    }
    GrayImage::try_new(img.width, img.height, out)
}

/// Sum-façade: apply all-ones 3x3 kernel (box sum with same pad).
pub fn box_sum_3x3(img: &GrayImage) -> Result<GrayImage, ConvErr> {
    let k = [[1.0; 3]; 3];
    conv2d_same3(img, &k)
}

/// Legacy name: treat as 1-row strip convolution helper used in older façades.
pub fn conv_at(x: &[f64], k: &[f64], i: usize) -> Option<f64> {
    if k.is_empty() || i + k.len() > x.len() {
        return None;
    }
    Some(k.iter().zip(&x[i..i + k.len()]).map(|(a, b)| a * b).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_pad_box_sum_corner() {
        // 2x2 all ones; corner sees 4 real + 5 zeros → sum 4
        let img = GrayImage::try_new(2, 2, vec![1.0, 1.0, 1.0, 1.0]).unwrap();
        let out = box_sum_3x3(&img).unwrap();
        assert!((out.data[0] - 4.0).abs() < 1e-12);
        assert_eq!(out.width, 2);
        assert_eq!(out.height, 2);
    }

    #[test]
    fn center_kernel_identity_interior() {
        let mut data = vec![0.0; 9];
        data[4] = 5.0; // center of 3x3
        let img = GrayImage::try_new(3, 3, data).unwrap();
        let mut k = [[0.0; 3]; 3];
        k[1][1] = 1.0;
        let out = conv2d_same3(&img, &k).unwrap();
        assert!((out.data[4] - 5.0).abs() < 1e-12);
        assert!(out.data[0].abs() < 1e-12);
    }

    #[test]
    fn bad_image_and_legacy() {
        assert_eq!(
            GrayImage::try_new(2, 2, vec![1.0]),
            Err(ConvErr::DimMismatch)
        );
        assert_eq!(conv_at(&[1.0, 2.0, 3.0], &[1.0, 0.0], 0), Some(1.0));
        assert_eq!(conv_at(&[1.0], &[1.0, 2.0], 0), None);
    }
}
