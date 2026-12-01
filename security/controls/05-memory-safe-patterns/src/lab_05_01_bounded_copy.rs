//! Lab 05-01 — Bounded buffer copy
//!
//! **WHY:** Memory-safe patterns refuse oversize copies.
//! **WORKED EXAMPLE:** copy at most capacity bytes.
//! **HARD MODE:** Rebuild without silent truncation surprises — return written count.
//! DEFENSIVE ONLY.

#[derive(Debug)]
pub struct BoundsError(pub String);

pub fn bounded_copy(dst: &mut [u8], src: &[u8], max_len: Option<usize>) -> Result<usize, BoundsError> {
    let limit = match max_len {
        Some(m) => m.min(dst.len()),
        None => dst.len(),
    };
    if src.len() > limit {
        return Err(BoundsError(format!(
            "src length {} exceeds bound {limit}",
            src.len()
        )));
    }
    dst[..src.len()].copy_from_slice(src);
    Ok(src.len())
}

pub fn safe_slice(buf: &[u8], offset: usize, length: usize) -> Result<&[u8], BoundsError> {
    let end = offset.checked_add(length).ok_or_else(|| BoundsError("slice out of bounds".into()))?;
    if end > buf.len() {
        return Err(BoundsError("slice out of bounds".into()));
    }
    Ok(&buf[offset..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_ok() {
        let mut dst = [0u8; 8];
        assert_eq!(bounded_copy(&mut dst, b"hi", None).unwrap(), 2);
        assert_eq!(&dst[..2], b"hi");
    }

    #[test]
    fn reject_oversize() {
        let mut dst = [0u8; 2];
        assert!(bounded_copy(&mut dst, b"abcd", None).is_err());
    }

    #[test]
    fn safe_slice_ok() {
        assert_eq!(safe_slice(b"abcdef", 2, 3).unwrap(), b"cde");
        assert!(safe_slice(b"ab", 1, 5).is_err());
    }
}
