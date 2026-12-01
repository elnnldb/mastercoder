//! Lab 13-01 — Matrix chain multiplication min multiplications
//!
//! **Why this matters:** Interval DP fills subranges `[i,j]` from smaller intervals — template
//! for parsing, polygon triangulation, and optimal BST variants.
//!
//! **Worked example:** dims `[1,2,3,4]` → split at k minimizes scalar multiplies → 18.
//!
//! **Complexity:** `O(n^3)` for n matrices; space `O(n^2)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// dims length n+1 for n matrices: matrix i is dims[i] x dims[i+1]
pub fn matrix_chain(dims: &[usize]) -> usize {
    let n = dims.len().saturating_sub(1);
    if n <= 1 {
        return 0;
    }
    let mut dp = vec![vec![0usize; n]; n];
    for len in 2..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            dp[i][j] = usize::MAX;
            for k in i..j {
                let cost = dp[i][k] + dp[k + 1][j] + dims[i] * dims[k + 1] * dims[j + 1];
                dp[i][j] = dp[i][j].min(cost);
            }
        }
    }
    dp[0][n - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcm() {
        // (1x2)*(2x3)*(3x4) → either order: 1*2*3 + 1*3*4 = 18 or 2*3*4 + 1*2*4 = 32 → 18
        assert_eq!(matrix_chain(&[1, 2, 3, 4]), 18);
        assert_eq!(matrix_chain(&[10, 20, 30]), 6000);
    }
}