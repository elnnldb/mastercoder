//! Lab 01-02 — Sliding window
//!
//! **Why this matters:** Many substring/subarray problems have an optimal window that only
//! expands or shrinks monotonically. Tracking counts in the window turns exponential brute force
//! into linear scans.
//!
//! **Worked example:** `"abcabcbb"` → expand until duplicate `b`, shrink from left until unique;
//! best length 3 (`"abc"`).
//!
//! **Complexity:** Both functions `O(n)` time, `O(1)` or `O(σ)` space (σ = alphabet size).
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Length of longest substring without repeating characters.
pub fn length_of_longest_substring(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut counts = [0i32; 256];
    let mut best = 0usize;
    let mut left = 0usize;
    for (right, &b) in bytes.iter().enumerate() {
        let idx = b as usize;
        counts[idx] += 1;
        // Shrink while this byte appears twice in the window.
        while counts[idx] > 1 {
            counts[bytes[left] as usize] -= 1;
            left += 1;
        }
        best = best.max(right - left + 1);
    }
    best
}

/// Minimum length of a contiguous subarray of which the sum is >= target.
/// Return 0 if impossible. nums are positive.
pub fn min_subarray_len(target: i32, nums: &[i32]) -> usize {
    let mut left = 0usize;
    let mut sum = 0i64;
    let mut best = usize::MAX;
    for right in 0..nums.len() {
        sum += nums[right] as i64;
        while sum >= target as i64 {
            best = best.min(right - left + 1);
            sum -= nums[left] as i64;
            left += 1;
        }
    }
    if best == usize::MAX {
        0
    } else {
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_unique() {
        assert_eq!(length_of_longest_substring("abcabcbb"), 3);
        assert_eq!(length_of_longest_substring("bbbbb"), 1);
        assert_eq!(length_of_longest_substring("pwwkew"), 3);
        assert_eq!(length_of_longest_substring(""), 0);
    }

    #[test]
    fn min_len() {
        assert_eq!(min_subarray_len(7, &[2, 3, 1, 2, 4, 3]), 2);
        assert_eq!(min_subarray_len(100, &[1, 2, 3]), 0);
    }
}