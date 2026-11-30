//! Lab 04-01 — Hash map two-sum (unsorted)
//!
//! **Why this matters:** Hash maps trade memory for expected O(1) lookups — the standard upgrade
//! when two pointers fail on unsorted data or you need complement = target - x.
//!
//! **Worked example:** `[3,2,4]`, target 6 → at index 2 see 4, map has 2@1 → `(1,2)`.
//!
//! **Complexity:** `O(n)` time, `O(n)` space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::collections::HashMap;

/// Return 0-based indices i < j with nums[i]+nums[j]==target.
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut seen: HashMap<i32, usize> = HashMap::new();
    for (i, &x) in nums.iter().enumerate() {
        if let Some(&j) = seen.get(&(target - x)) {
            return Some((j, i));
        }
        seen.insert(x, i);
    }
    None
}

/// First recurring character in s, if any.
pub fn first_recurring(s: &str) -> Option<char> {
    let mut seen = std::collections::HashSet::new();
    for ch in s.chars() {
        if !seen.insert(ch) {
            return Some(ch);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum_hash() {
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
        assert_eq!(two_sum(&[1, 2, 3], 7), None);
    }

    #[test]
    fn recurring() {
        assert_eq!(first_recurring("acbbac"), Some('b'));
        assert_eq!(first_recurring("abc"), None);
    }
}