//! Lab 01-01 — NCHW tensor size and flat index
//!
//! **WHY:** Wrong layout math silently corrupts training; OOB must error, not wrap.
//! **WORKED EXAMPLE:** N=1,C=3,H=2,W=2 → numel=12; index (0,1,1,0) maps via strides.
//! **HARD MODE:** Wipe; rebuild NchwShape + index with overflow-safe mul.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NchwShape {
    pub n: usize,
    pub c: usize,
    pub h: usize,
    pub w: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NchwStrides {
    pub n: usize,
    pub c: usize,
    pub h: usize,
    pub w: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TensorErr {
    Overflow,
    OutOfBounds,
    ZeroDim,
}

impl NchwShape {
    pub fn try_new(n: usize, c: usize, h: usize, w: usize) -> Result<Self, TensorErr> {
        if n == 0 || c == 0 || h == 0 || w == 0 {
            return Err(TensorErr::ZeroDim);
        }
        Ok(Self { n, c, h, w })
    }

    pub fn numel(&self) -> Result<usize, TensorErr> {
        self.n
            .checked_mul(self.c)
            .and_then(|v| v.checked_mul(self.h))
            .and_then(|v| v.checked_mul(self.w))
            .ok_or(TensorErr::Overflow)
    }

    /// Contiguous NCHW strides: [C*H*W, H*W, W, 1].
    pub fn strides(&self) -> Result<NchwStrides, TensorErr> {
        let w = self.w;
        let h = self.h.checked_mul(w).ok_or(TensorErr::Overflow)?;
        let c = self.c.checked_mul(h).ok_or(TensorErr::Overflow)?;
        Ok(NchwStrides {
            n: c,
            c: h,
            h: w,
            w: 1,
        })
    }
}

pub fn numel(n: usize, c: usize, h: usize, w: usize) -> Option<usize> {
    NchwShape::try_new(n, c, h, w).ok()?.numel().ok()
}

pub fn flat_index(shape: NchwShape, n: usize, c: usize, h: usize, w: usize) -> Result<usize, TensorErr> {
    if n >= shape.n || c >= shape.c || h >= shape.h || w >= shape.w {
        return Err(TensorErr::OutOfBounds);
    }
    let st = shape.strides()?;
    n.checked_mul(st.n)
        .and_then(|v| v.checked_add(c.checked_mul(st.c)?))
        .and_then(|v| v.checked_add(h.checked_mul(st.h)?))
        .and_then(|v| v.checked_add(w.checked_mul(st.w)?))
        .ok_or(TensorErr::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numel_and_strides() {
        let s = NchwShape::try_new(1, 3, 2, 2).unwrap();
        assert_eq!(s.numel().unwrap(), 12);
        assert_eq!(numel(1, 3, 2, 2), Some(12));
        let st = s.strides().unwrap();
        assert_eq!(st, NchwStrides { n: 12, c: 4, h: 2, w: 1 });
    }

    #[test]
    fn flat_index_ok_and_oob() {
        let s = NchwShape::try_new(2, 3, 4, 5).unwrap();
        assert_eq!(flat_index(s, 1, 2, 3, 4).unwrap(), 1 * 60 + 2 * 20 + 3 * 5 + 4);
        assert_eq!(flat_index(s, 2, 0, 0, 0), Err(TensorErr::OutOfBounds));
        assert_eq!(flat_index(s, 0, 0, 0, 5), Err(TensorErr::OutOfBounds));
    }

    #[test]
    fn zero_dim_rejected() {
        assert_eq!(NchwShape::try_new(1, 0, 2, 2), Err(TensorErr::ZeroDim));
        assert_eq!(numel(1, 0, 2, 2), None);
    }
}
