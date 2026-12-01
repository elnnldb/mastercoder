//! Lab 08-01 — RGB buffer WxHx3 indexing
//!
//! **WHY:** Off-by-one channel strides corrupt pixels; OOB must error.
//! **WORKED EXAMPLE:** row=1,col=1,w=2,c=0 → index 9 in row-major RGB.
//! **HARD MODE:** Wipe; rebuild RgbImage::pixel_index + get/set.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbImage {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>, // len = w*h*3
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImgErr {
    BadDims,
    BadLen,
    OutOfBounds,
    BadChannel,
}

impl RgbImage {
    pub fn new(width: usize, height: usize) -> Result<Self, ImgErr> {
        if width == 0 || height == 0 {
            return Err(ImgErr::BadDims);
        }
        let len = width
            .checked_mul(height)
            .and_then(|v| v.checked_mul(3))
            .ok_or(ImgErr::BadDims)?;
        Ok(Self {
            width,
            height,
            data: vec![0; len],
        })
    }

    pub fn from_raw(width: usize, height: usize, data: Vec<u8>) -> Result<Self, ImgErr> {
        let img = Self::new(width, height)?;
        if data.len() != img.data.len() {
            return Err(ImgErr::BadLen);
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    pub fn pixel_index(&self, row: usize, col: usize, channel: usize) -> Result<usize, ImgErr> {
        if channel >= 3 {
            return Err(ImgErr::BadChannel);
        }
        if row >= self.height || col >= self.width {
            return Err(ImgErr::OutOfBounds);
        }
        Ok(((row * self.width) + col) * 3 + channel)
    }

    pub fn get(&self, row: usize, col: usize, channel: usize) -> Result<u8, ImgErr> {
        let i = self.pixel_index(row, col, channel)?;
        Ok(self.data[i])
    }

    pub fn set(&mut self, row: usize, col: usize, channel: usize, v: u8) -> Result<(), ImgErr> {
        let i = self.pixel_index(row, col, channel)?;
        self.data[i] = v;
        Ok(())
    }
}

pub fn idx(row: usize, col: usize, w: usize, c: usize) -> Option<usize> {
    let img = RgbImage::new(w, 1.max(row + 1)).ok()?;
    // height only needs to cover row; use synthetic height
    let img = RgbImage {
        width: w,
        height: row + 1,
        data: vec![0; w * (row + 1) * 3],
    };
    img.pixel_index(row, col, c).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_formula() {
        assert_eq!(idx(1, 1, 2, 0), Some(9));
        let mut img = RgbImage::new(2, 2).unwrap();
        img.set(1, 1, 0, 42).unwrap();
        assert_eq!(img.get(1, 1, 0).unwrap(), 42);
        assert_eq!(img.pixel_index(1, 1, 0).unwrap(), 9);
    }

    #[test]
    fn oob_channel_and_dims() {
        let img = RgbImage::new(2, 2).unwrap();
        assert_eq!(img.pixel_index(0, 0, 3), Err(ImgErr::BadChannel));
        assert_eq!(img.pixel_index(2, 0, 0), Err(ImgErr::OutOfBounds));
        assert_eq!(RgbImage::new(0, 2), Err(ImgErr::BadDims));
        assert_eq!(
            RgbImage::from_raw(1, 1, vec![1, 2]),
            Err(ImgErr::BadLen)
        );
    }
}
