//! Lab 13-02 — Assignment / TSP mini: min cost assign jobs
//!
//! **Why this matters:** Bitmask DP assigns unique resources over subsets — foundation for
//! small TSP and scheduling with n ≤ 20.
//!
//! **Worked example:** 3×3 cost matrix → best assignment picks disjoint jobs → total 9.
//!
//! **Complexity:** `O(n² 2^n)` time, `O(2^n)` space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// cost[i][j] = cost of person i doing job j; n×n. Min total assignment cost.
pub fn min_assignment(cost: &[Vec<i32>]) -> i32 {
    let n = cost.len();
    if n == 0 {
        return 0;
    }
    let full = (1usize << n) - 1;
    let mut dp = vec![i32::MAX; 1 << n];
    dp[0] = 0;
    for mask in 0..=full {
        if dp[mask] == i32::MAX {
            continue;
        }
        let i = mask.count_ones() as usize;
        if i >= n {
            continue;
        }
        for j in 0..n {
            if mask & (1 << j) != 0 {
                continue;
            }
            let nmask = mask | (1 << j);
            dp[nmask] = dp[nmask].min(dp[mask] + cost[i][j]);
        }
    }
    dp[full]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign() {
        let c = vec![vec![9, 2, 7], vec![6, 4, 3], vec![5, 8, 1]];
        assert_eq!(min_assignment(&c), 9); // 2+6+1 or equivalents
    }
}