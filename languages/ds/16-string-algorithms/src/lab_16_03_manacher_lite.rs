//! Lab 16-03 — Longest palindromic substring (any correct O(n²) or better)
//!
//! **Why this matters:** Palindrome centers appear in DP, expand-around-center, and Manacher —
//! knowing at least one linear or quadratic method unlocks many string variants.
//!
//! **Worked example:** `"babad"` longest palindrome `"bab"` or `"aba"` (both length 3).
//!
//! **Complexity:** Expand-around-center `O(n²)` time, `O(1)` extra space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Longest palindromic substring in `s`.
pub fn longest_palindrome(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    if n == 0 {
        return String::new();
    }
    let mut best_l = 0usize;
    let mut best_r = 0usize;

    let mut try_center = |mut l: usize, mut r: usize| {
        if r >= n || chars[l] != chars[r] {
            return;
        }
        while l > 0 && r + 1 < n && chars[l - 1] == chars[r + 1] {
            l -= 1;
            r += 1;
        }
        if r - l >= best_r - best_l {
            best_l = l;
            best_r = r;
        }
    };

    for i in 0..n {
        try_center(i, i);
        if i + 1 < n {
            try_center(i, i + 1);
        }
    }
    chars[best_l..=best_r].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pal() {
        let a = longest_palindrome("babad");
        assert!(a == "bab" || a == "aba");
        assert_eq!(longest_palindrome("cbbd"), "bb");
        assert_eq!(longest_palindrome("a"), "a");
    }
}