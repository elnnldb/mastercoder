//! Lab 12-03 — LIS length in O(n log n)
//!
//! **Why this matters:** Patience-sorting LIS replaces the O(n²) table with binary search
//! on tail lengths — a frequent follow-up in interviews.
//!
//! **Worked example:** `[10,9,2,5,3,7,101,18]` → tails `[2,3,7,18]` → length 4.
//!
//! **Complexity:** `O(n log n)` time, `O(n)` space for tails.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn lis_len(nums: &[i32]) -> usize {
    let mut tails: Vec<i32> = Vec::new();
    for &x in nums {
        let pos = tails.partition_point(|&t| t < x);
        if pos == tails.len() {
            tails.push(x);
        } else {
            tails[pos] = x;
        }
    }
    tails.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lis() {
        assert_eq!(lis_len(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
        assert_eq!(lis_len(&[0, 1, 0, 3, 2, 3]), 4);
        assert_eq!(lis_len(&[]), 0);
    }
}