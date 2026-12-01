//! Lab 06-01 — Mergesort
//!
//! **Why this matters:** Merge sort is stable, predictable O(n log n), and the merge step is
//! reusable wherever two sorted sequences must combine — lists, files, parallel sorts.
//!
//! **Worked example:** `[5,1,4,2]` → split, sort halves `[1,5]`, `[2,4]`, merge → `[1,2,4,5]`.
//!
//! **Complexity:** Time `O(n log n)`; space `O(n)` for the buffer in this slice version.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn mergesort(nums: &mut [i32]) {
    if nums.len() <= 1 {
        return;
    }
    let mid = nums.len() / 2;
    mergesort(&mut nums[..mid]);
    mergesort(&mut nums[mid..]);
    let mut buf = nums.to_vec();
    let (mut i, mut j, mut k) = (0, mid, 0);
    while i < mid && j < nums.len() {
        if buf[i] <= buf[j] {
            nums[k] = buf[i];
            i += 1;
        } else {
            nums[k] = buf[j];
            j += 1;
        }
        k += 1;
    }
    while i < mid {
        nums[k] = buf[i];
        i += 1;
        k += 1;
    }
    while j < nums.len() {
        nums[k] = buf[j];
        j += 1;
        k += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts() {
        let mut a = vec![5, 1, 4, 2, 8, 0];
        mergesort(&mut a);
        assert_eq!(a, vec![0, 1, 2, 4, 5, 8]);
        let mut b: Vec<i32> = vec![];
        mergesort(&mut b);
        assert!(b.is_empty());
    }
}