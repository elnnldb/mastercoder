//! Lab 01-03 — Prefix sums
//!
//! **Why this matters:** Prefix arrays turn range sums into O(1) lookups and power subarray-count
//! tricks with hash maps (`prefix[j] - prefix[i] = k`). Essential for static arrays queried often.
//!
//! **Worked example:** `nums = [1,1,1]`, `k = 2`. Prefix 0→1→2→3; pairs (0,1) and (1,2) differ by 2 → answer 2.
//!
//! **Complexity:** Build `O(n)`; range sum `O(1)`; subarray sum k with map `O(n)` time, `O(n)` space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Build prefix where prefix[0]=0 and prefix[i+1] = sum(nums[0..=i]).
pub fn build_prefix(nums: &[i64]) -> Vec<i64> {
    let mut prefix = Vec::with_capacity(nums.len() + 1);
    prefix.push(0);
    let mut run = 0i64;
    for &x in nums {
        run += x;
        prefix.push(run);
    }
    prefix
}

/// Sum of nums[l..=r] using prefix (inclusive). Assume valid indices.
pub fn range_sum(prefix: &[i64], l: usize, r: usize) -> i64 {
    prefix[r + 1] - prefix[l]
}

/// Count number of subarrays that sum to `k` (any integers, including negatives).
pub fn subarray_sum_equals_k(nums: &[i32], k: i32) -> i32 {
    use std::collections::HashMap;
    let mut freq: HashMap<i64, i32> = HashMap::new();
    freq.insert(0, 1);
    let mut sum = 0i64;
    let mut count = 0i32;
    for &x in nums {
        sum += x as i64;
        // Any earlier prefix with value sum - k pairs with current position.
        if let Some(&c) = freq.get(&(sum - k as i64)) {
            count += c;
        }
        *freq.entry(sum).or_insert(0) += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_range() {
        let p = build_prefix(&[1, 2, 3, 4]);
        assert_eq!(p, vec![0, 1, 3, 6, 10]);
        assert_eq!(range_sum(&p, 1, 3), 9);
        assert_eq!(range_sum(&p, 0, 0), 1);
    }

    #[test]
    fn equals_k() {
        assert_eq!(subarray_sum_equals_k(&[1, 1, 1], 2), 2);
        assert_eq!(subarray_sum_equals_k(&[1, 2, 3], 3), 2);
    }
}