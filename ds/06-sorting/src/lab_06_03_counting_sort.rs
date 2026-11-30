//! Lab 06-03 — Counting sort for non-negative integers ≤ max_val
//!
//! **Why this matters:** When the key range is small, counting sort beats comparison bounds
//! with O(n + k) stability — useful in radix sort and frequency problems.
//!
//! **Worked example:** `[4,2,2,8]`, max 8 → count bucket → emit 1,2,2,4,8.
//!
//! **Complexity:** Time `O(n + max_val)`, space `O(max_val)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn counting_sort(nums: &[u32], max_val: u32) -> Vec<u32> {
    let mut freq = vec![0usize; max_val as usize + 1];
    for &x in nums {
        freq[x as usize] += 1;
    }
    let mut out = Vec::with_capacity(nums.len());
    for (val, &cnt) in freq.iter().enumerate() {
        for _ in 0..cnt {
            out.push(val as u32);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts() {
        assert_eq!(
            counting_sort(&[4, 2, 2, 8, 3, 3, 1], 8),
            vec![1, 2, 2, 3, 3, 4, 8]
        );
    }
}