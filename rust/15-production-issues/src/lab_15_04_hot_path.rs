//! Lab 15-04 — Hot path: avoid alloc
//!
//! # Learn the hard way
//!
//! Measure first. Then kill needless `collect`/`clone` on the hot path.
//! Iterators over `&[T]` do not allocate.

pub fn count_byte(hay: &[u8], needle: u8) -> usize {
    hay.iter().filter(|&&b| b == needle).count()
}

pub fn sum_ref(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hot() {
        assert_eq!(count_byte(b"abaca", b'a'), 3);
        assert_eq!(sum_ref(&[1, 2, 3]), 6);
    }
}
