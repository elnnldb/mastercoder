//! Lab 17-02 — DoS bounds
//!
//! # Learn the hard way
//!
//! Byte indexing into UTF-8 panics mid-codepoint. Cap allocations with
//! checked math — `usize::MAX * 4` is how OOM starts.

pub fn take_at_most(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => &s[..idx],
        None => s,
    }
}

pub fn checked_mul_buf(count: usize, size: usize, cap: usize) -> Result<usize, &'static str> {
    let n = count.checked_mul(size).ok_or("overflow")?;
    if n > cap {
        return Err("over cap");
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds() {
        assert_eq!(take_at_most("abcdef", 3), "abc");
        assert_eq!(take_at_most("привет", 2), "пр");
        assert_eq!(checked_mul_buf(4, 8, 100).unwrap(), 32);
        assert!(checked_mul_buf(usize::MAX, 4, 100).is_err());
        assert!(checked_mul_buf(40, 4, 100).is_err());
    }
}
