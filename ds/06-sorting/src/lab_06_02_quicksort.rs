//! Lab 06-02 — Quicksort (Hoare or Lomuto)
//!
//! **Why this matters:** Quicksort is in-place and cache-friendly; partition invariants explain
//! many selection and Dutch-flag variants.
//!
//! **Worked example:** Partition on pivot places smaller left, larger right, then recurse on both sides.
//!
//! **Complexity:** Expected `O(n log n)` time, `O(log n)` stack; worst `O(n^2)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn quicksort(nums: &mut [i32]) {
    fn sort_slice(a: &mut [i32]) {
        if a.len() <= 1 {
            return;
        }
        let pivot = a[a.len() / 2];
        let (mut i, mut j) = (0usize, a.len() - 1);
        loop {
            while a[i] < pivot {
                i += 1;
            }
            while a[j] > pivot {
                if j == 0 {
                    break;
                }
                j -= 1;
            }
            if i >= j {
                break;
            }
            a.swap(i, j);
            if i < usize::MAX {
                i += 1;
            }
            if j > 0 {
                j -= 1;
            }
        }
        if i > 0 {
            sort_slice(&mut a[..i]);
        }
        if i < a.len() {
            sort_slice(&mut a[i..]);
        }
    }
    sort_slice(nums);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts() {
        let mut a = vec![3, 6, 8, 10, 1, 2, 1];
        quicksort(&mut a);
        assert_eq!(a, vec![1, 1, 2, 3, 6, 8, 10]);
    }
}