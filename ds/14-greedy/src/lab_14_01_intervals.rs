//! Lab 14-01 — Max non-overlapping intervals
//!
//! **Why this matters:** Sorting by end time and greedily picking intervals is the standard
//! resource-scheduling proof template (exchange argument).
//!
//! **Worked example:** Pick [1,2],[2,3],[3,4] instead of overlapping [1,3] → count 3.
//!
//! **Complexity:** `O(n log n)` sort; `O(n)` scan.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// intervals as [start, end); return max count selectable without overlap.
pub fn max_non_overlapping(intervals: &[[i32; 2]]) -> usize {
    let mut v: Vec<_> = intervals.to_vec();
    v.sort_by_key(|x| x[1]);
    let mut count = 0usize;
    let mut end = i32::MIN;
    for iv in v {
        if iv[0] >= end {
            count += 1;
            end = iv[1];
        }
    }
    count
}

/// Min arrows to burst balloons (inclusive intervals [start,end]).
pub fn find_min_arrows(points: &[[i32; 2]]) -> i32 {
    if points.is_empty() {
        return 0;
    }
    let mut v: Vec<_> = points.to_vec();
    v.sort_by_key(|x| x[1]);
    let mut arrows = 1i32;
    let mut pos = v[0][1];
    for p in v.iter().skip(1) {
        if p[0] > pos {
            arrows += 1;
            pos = p[1];
        }
    }
    arrows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intervals() {
        assert_eq!(
            max_non_overlapping(&[[1, 2], [2, 3], [3, 4], [1, 3]]),
            3
        );
        assert_eq!(
            find_min_arrows(&[[10, 16], [2, 8], [1, 6], [7, 12]]),
            2
        );
    }
}