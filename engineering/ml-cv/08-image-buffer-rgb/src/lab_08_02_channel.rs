//! Lab 08-02 — Channel allowlist + crop rect bounds
//!
//! **WHY:** Crops that exceed image bounds must fail, not clamp silently in labs.
//! **WORKED EXAMPLE:** 4x4 image crop (1,1,2,2) yields 2x2; (3,3,2,2) OOB.
//! **HARD MODE:** Wipe; rebuild crop_rgb + chan_ok.

use crate::lab_08_01_index::{ImgErr, RgbImage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

pub fn chan_ok(c: usize) -> bool {
    c < 3
}

pub fn crop_rgb(img: &RgbImage, r: Rect) -> Result<RgbImage, ImgErr> {
    if r.w == 0 || r.h == 0 {
        return Err(ImgErr::BadDims);
    }
    let x2 = r.x.checked_add(r.w).ok_or(ImgErr::OutOfBounds)?;
    let y2 = r.y.checked_add(r.h).ok_or(ImgErr::OutOfBounds)?;
    if x2 > img.width || y2 > img.height {
        return Err(ImgErr::OutOfBounds);
    }
    let mut out = RgbImage::new(r.w, r.h)?;
    for row in 0..r.h {
        for col in 0..r.w {
            for c in 0..3 {
                let v = img.get(r.y + row, r.x + col, c)?;
                out.set(row, col, c, v)?;
            }
        }
    }
    Ok(out)
}

pub fn extract_channel(img: &RgbImage, channel: usize) -> Result<Vec<u8>, ImgErr> {
    if !chan_ok(channel) {
        return Err(ImgErr::BadChannel);
    }
    let mut out = Vec::with_capacity(img.width * img.height);
    for row in 0..img.height {
        for col in 0..img.width {
            out.push(img.get(row, col, channel)?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_inside_bounds() {
        let mut img = RgbImage::new(4, 4).unwrap();
        img.set(1, 1, 0, 7).unwrap();
        img.set(1, 1, 1, 8).unwrap();
        img.set(1, 1, 2, 9).unwrap();
        let cropped = crop_rgb(
            &img,
            Rect {
                x: 1,
                y: 1,
                w: 2,
                h: 2,
            },
        )
        .unwrap();
        assert_eq!(cropped.width, 2);
        assert_eq!(cropped.height, 2);
        assert_eq!(cropped.get(0, 0, 0).unwrap(), 7);
        assert!(chan_ok(2));
        assert!(!chan_ok(3));
    }

    #[test]
    fn crop_oob_and_channel_extract() {
        let img = RgbImage::new(4, 4).unwrap();
        assert_eq!(
            crop_rgb(
                &img,
                Rect {
                    x: 3,
                    y: 3,
                    w: 2,
                    h: 2
                }
            ),
            Err(ImgErr::OutOfBounds)
        );
        assert_eq!(
            crop_rgb(
                &img,
                Rect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 1
                }
            ),
            Err(ImgErr::BadDims)
        );
        let mut img = RgbImage::new(2, 1).unwrap();
        img.set(0, 0, 1, 55).unwrap();
        let g = extract_channel(&img, 1).unwrap();
        assert_eq!(g, vec![55, 0]);
        assert_eq!(extract_channel(&img, 3), Err(ImgErr::BadChannel));
    }
}
