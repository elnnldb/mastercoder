//! Lab 00-01 — Ratio metrics
//!
//! **WHY:** Ratio = uncompressed / compressed (higher = better savings).
//! **HARD MODE:** Blank and rebuild.

/// Compression ratio; returns None if compressed is empty.
pub fn ratio(uncompressed_len: usize, compressed_len: usize) -> Option<f64> {
    if compressed_len == 0 {
        return None;
    }
    Some(uncompressed_len as f64 / compressed_len as f64)
}

/// Bytes saved (saturating at 0).
pub fn bytes_saved(uncompressed_len: usize, compressed_len: usize) -> usize {
    uncompressed_len.saturating_sub(compressed_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratio_basic() {
        assert!((ratio(100, 25).unwrap() - 4.0).abs() < 1e-9);
        assert_eq!(bytes_saved(100, 25), 75);
        assert!(ratio(10, 0).is_none());
    }
}
