//! Lab 07-01 — Lower / upper bound on sorted ascending slice
//!
//! **Why this matters:** Bounds are the primitive behind `bisect` — first/last positions for
//! inserts, ranges of equal keys, and rank queries on sorted data.
//!
//! **Worked example:** `[1,2,2,2,4]`, x=2 → lower 1, upper 4 (first >2 at index 4).
//!
//! **Complexity:** `O(log n)` time, `O(1)` space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// First index i where a[i] >= x, or a.len() if none.
pub fn lower_bound(a: &[i32], x: i32) -> usize {
    let mut lo = 0usize;
    let mut hi = a.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if a[mid] < x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// First index i where a[i] > x, or a.len() if none.
pub fn upper_bound(a: &[i32], x: i32) -> usize {
    let mut lo = 0usize;
    let mut hi = a.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if a[mid] <= x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds() {
        let a = [1, 2, 2, 2, 4, 5];
        assert_eq!(lower_bound(&a, 2), 1);
        assert_eq!(upper_bound(&a, 2), 4);
        assert_eq!(lower_bound(&a, 3), 4);
        assert_eq!(lower_bound(&a, 6), 6);
    }
}