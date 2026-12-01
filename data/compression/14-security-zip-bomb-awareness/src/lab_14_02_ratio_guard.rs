//! Lab 14-02 — Reject pathological expansion ratios (defensive)

pub fn ratio_ok(compressed_len: usize, expanded_len: usize, max_ratio: u64) -> bool {
    if compressed_len == 0 {
        return expanded_len == 0;
    }
    let r = (expanded_len as u64) / (compressed_len as u64).max(1);
    r <= max_ratio
}

pub fn accept_expand(compressed_len: usize, expanded_len: usize, max_out: usize, max_ratio: u64) -> bool {
    expanded_len <= max_out && ratio_ok(compressed_len, expanded_len, max_ratio)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards() {
        assert!(accept_expand(100, 400, 10_000, 100));
        assert!(!accept_expand(100, 50_000, 10_000, 100)); // max_out
        assert!(!accept_expand(10, 10_000, 1_000_000, 100)); // ratio
    }
}
