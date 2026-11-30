//! Lab 07-03 — Search in rotated sorted array (distinct elements)
//!
//! **Why this matters:** Rotation breaks global order but one half is always sorted;
//! deciding which half contains the pivot guides O(log n) search.
//!
//! **Worked example:** `[4,5,6,7,0,1,2]`, target 0 — mid 7, left half sorted, 0 not in [4,7] → go right → index 4.
//!
//! **Complexity:** `O(log n)` time, `O(1)` space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Return index of `target` in rotated sorted `nums`, if present.
pub fn search_rotated(nums: &[i32], target: i32) -> Option<usize> {
    if nums.is_empty() {
        return None;
    }
    let mut lo = 0usize;
    let mut hi = nums.len() - 1;
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        if nums[mid] == target {
            return Some(mid);
        }
        if nums[lo] <= nums[mid] {
            if nums[lo] <= target && target < nums[mid] {
                hi = mid.saturating_sub(1);
            } else {
                lo = mid + 1;
            }
        } else if nums[mid] < target && target <= nums[hi] {
            lo = mid + 1;
        } else {
            hi = mid.saturating_sub(1);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotated() {
        assert_eq!(search_rotated(&[4, 5, 6, 7, 0, 1, 2], 0), Some(4));
        assert_eq!(search_rotated(&[4, 5, 6, 7, 0, 1, 2], 3), None);
        assert_eq!(search_rotated(&[1], 1), Some(0));
    }
}