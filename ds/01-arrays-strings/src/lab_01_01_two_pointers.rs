//! Lab 01-01 — Two pointers
//!
//! **Why this matters:** Sorted arrays and in-place rearrangement are staples of interviews.
//! Two pointers collapse nested scans into a single pass when monotonicity gives a move rule.
//!
//! **Worked example:** `nums = [1,2,3,4,6]`, `target = 10`. Left at 1, right at 6 → sum 7 →
//! move left. At (4,6) sum is 10 → return `(3,4)`.
//!
//! **Complexity:** Two-sum on sorted: `O(n)` time, `O(1)` space; reverse/move_zeros: `O(n)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Indices i < j such that nums[i] + nums[j] == target. nums is sorted ascending.
pub fn two_sum_sorted(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut left = 0usize;
    let mut right = nums.len().saturating_sub(1);
    while left < right {
        let sum = nums[left] + nums[right];
        if sum == target {
            return Some((left, right));
        }
        if sum < target {
            left += 1;
        } else {
            right -= 1;
        }
    }
    None
}

/// Reverse the slice in place.
pub fn reverse_in_place<T>(xs: &mut [T]) {
    let mut i = 0usize;
    let mut j = xs.len().saturating_sub(1);
    while i < j {
        xs.swap(i, j);
        i += 1;
        j -= 1;
    }
}

/// Move all zeros to the end, preserving relative order of non-zeros. In-place.
pub fn move_zeros(nums: &mut [i32]) {
    // `write` marks the next slot for a non-zero; everything before is stable.
    let mut write = 0usize;
    for read in 0..nums.len() {
        if nums[read] != 0 {
            nums.swap(write, read);
            write += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum() {
        assert_eq!(two_sum_sorted(&[1, 2, 3, 4, 6], 10), Some((3, 4)));
        assert_eq!(two_sum_sorted(&[1, 2, 3], 100), None);
    }

    #[test]
    fn reverse_and_zeros() {
        let mut v = vec![1, 2, 3, 4];
        reverse_in_place(&mut v);
        assert_eq!(v, vec![4, 3, 2, 1]);
        let mut z = vec![0, 1, 0, 3, 12];
        move_zeros(&mut z);
        assert_eq!(z, vec![1, 3, 12, 0, 0]);
    }
}