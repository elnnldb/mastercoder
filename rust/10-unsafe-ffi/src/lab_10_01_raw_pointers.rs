//! Lab 10-01 — Safe wrapper over raw pointers
//!
//! # Learn the hard way
//!
//! `unsafe` unlocks raw pointers — YOU uphold the invariants. Prefer
//! building from `Vec` and reclaiming in `Drop`. Empty buffers must not
//! call `from_raw_parts` with a bad pointer+len pair.

pub struct OwnedBuf {
    ptr: *mut u8,
    len: usize,
    cap: usize,
}

impl OwnedBuf {
    pub fn zeros(len: usize) -> Self {
        let mut v = vec![0u8; len];
        let ptr = v.as_mut_ptr();
        let cap = v.capacity();
        std::mem::forget(v);
        OwnedBuf { ptr, len, cap }
    }

    pub fn as_slice(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl Drop for OwnedBuf {
    fn drop(&mut self) {
        unsafe {
            let _ = Vec::from_raw_parts(self.ptr, self.len, self.cap);
        }
    }
}

unsafe impl Send for OwnedBuf {}
unsafe impl Sync for OwnedBuf {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeros_buf() {
        let b = OwnedBuf::zeros(4);
        assert_eq!(b.as_slice(), &[0, 0, 0, 0]);
        assert_eq!(b.len(), 4);
    }

    #[test]
    fn zeros_empty() {
        let b = OwnedBuf::zeros(0);
        assert_eq!(b.as_slice(), &[] as &[u8]);
        assert_eq!(b.len(), 0);
    }
}
