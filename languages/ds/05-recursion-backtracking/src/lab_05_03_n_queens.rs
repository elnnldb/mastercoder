//! Lab 05-03 — N-Queens count
//!
//! **Why this matters:** N-queens is the classic constraint-propagation exercise: prune columns
//! and diagonals early so search stays feasible for interview-sized n.
//!
//! **Worked example:** n=4 — two solutions; backtrack when a queen would attack another on row placement.
//!
//! **Complexity:** Exponential in n; pruning cuts branches heavily vs naive n^n.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Number of distinct solutions to place n queens on n×n board.
pub fn total_n_queens(n: i32) -> i32 {
    let n = n as usize;
    if n == 0 {
        return 0;
    }
    let mut cols = vec![false; n];
    let mut diag1 = vec![false; 2 * n]; // r + c
    let mut diag2 = vec![false; 2 * n]; // r - c + n
    let mut count = 0i32;

    fn dfs(
        row: usize,
        n: usize,
        cols: &mut [bool],
        diag1: &mut [bool],
        diag2: &mut [bool],
        count: &mut i32,
    ) {
        if row == n {
            *count += 1;
            return;
        }
        for col in 0..n {
            let d1 = row + col;
            let d2 = row + n - col;
            if cols[col] || diag1[d1] || diag2[d2] {
                continue;
            }
            cols[col] = true;
            diag1[d1] = true;
            diag2[d2] = true;
            dfs(row + 1, n, cols, diag1, diag2, count);
            cols[col] = false;
            diag1[d1] = false;
            diag2[d2] = false;
        }
    }
    dfs(0, n, &mut cols, &mut diag1, &mut diag2, &mut count);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queens() {
        assert_eq!(total_n_queens(1), 1);
        assert_eq!(total_n_queens(4), 2);
        assert_eq!(total_n_queens(8), 92);
    }
}