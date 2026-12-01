//! Lab 12-02 — Knapsack & LCS
//!
//! **Why this matters:** 0/1 knapsack and LCS are the canonical 2D DP tables — subset choice
//! on one axis, prefix alignment on the other.
//!
//! **Worked example:** weights `[1,2,3]`, values `[6,10,12]`, W=5 → take items 1 and 2 → 22.
//!
//! **Complexity:** Knapsack `O(nW)`; LCS `O(nm)` time and space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// 0/1 knapsack max value; weights/values same length; capacity W.
pub fn knapsack(weights: &[usize], values: &[i32], w: usize) -> i32 {
    let mut dp = vec![0i32; w + 1];
    for i in 0..weights.len() {
        for cap in (weights[i]..=w).rev() {
            dp[cap] = dp[cap].max(dp[cap - weights[i]] + values[i]);
        }
    }
    dp[w]
}

pub fn lcs_len(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        let mut prev = 0usize;
        for j in 1..=b.len() {
            let temp = dp[j];
            if a[i - 1] == b[j - 1] {
                dp[j] = prev + 1;
            } else {
                dp[j] = dp[j].max(dp[j - 1]);
            }
            prev = temp;
        }
    }
    dp[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knap_lcs() {
        assert_eq!(knapsack(&[1, 2, 3], &[6, 10, 12], 5), 22);
        assert_eq!(lcs_len("abcde", "ace"), 3);
        assert_eq!(lcs_len("abc", "def"), 0);
    }
}