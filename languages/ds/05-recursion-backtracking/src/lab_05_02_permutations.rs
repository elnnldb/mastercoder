//! Lab 05-02 — Permutations
//!
//! **Why this matters:** Permutations teach swap-based backtracking and used[] marking — core
//! when order matters and elements must appear exactly once.
//!
//! **Worked example:** `[1,2,3]` — fix index 0 with each choice, recurse on remaining positions → 6 permutations.
//!
//! **Complexity:** `O(n · n!)` output size; `O(n)` stack depth.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// All permutations of distinct nums.
pub fn permute(nums: &[i32]) -> Vec<Vec<i32>> {
    let mut out = Vec::new();
    let mut path = Vec::new();
    let mut used = vec![false; nums.len()];

    fn dfs(
        nums: &[i32],
        used: &mut [bool],
        path: &mut Vec<i32>,
        out: &mut Vec<Vec<i32>>,
    ) {
        if path.len() == nums.len() {
            out.push(path.clone());
            return;
        }
        for i in 0..nums.len() {
            if used[i] {
                continue;
            }
            used[i] = true;
            path.push(nums[i]);
            dfs(nums, used, path, out);
            path.pop();
            used[i] = false;
        }
    }
    dfs(nums, &mut used, &mut path, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perms() {
        let mut got = permute(&[1, 2, 3]);
        got.sort();
        let mut expect = vec![
            vec![1, 2, 3],
            vec![1, 3, 2],
            vec![2, 1, 3],
            vec![2, 3, 1],
            vec![3, 1, 2],
            vec![3, 2, 1],
        ];
        expect.sort();
        assert_eq!(got, expect);
    }
}