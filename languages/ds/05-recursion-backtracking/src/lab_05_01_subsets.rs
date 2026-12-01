//! Lab 05-01 — Subsets
//!
//! **Why this matters:** Subset generation is the template for backtracking: choose/include,
//! recurse on the remainder, undo. That shape covers combinations, partitioning, and constraint search.
//!
//! **Worked example:** `[1,2,3]` → include/exclude 1 → branches for 2 and 3 → 2³ = 8 subsets.
//!
//! **Complexity:** `O(n · 2^n)` time to emit all subsets; `O(n)` recursion depth.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// All subsets of nums (unique elements). Order of subsets may vary; tests sort.
pub fn subsets(nums: &[i32]) -> Vec<Vec<i32>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    fn dfs(i: usize, nums: &[i32], cur: &mut Vec<i32>, out: &mut Vec<Vec<i32>>) {
        if i == nums.len() {
            out.push(cur.clone());
            return;
        }
        cur.push(nums[i]);
        dfs(i + 1, nums, cur, out);
        cur.pop();
        dfs(i + 1, nums, cur, out);
    }
    dfs(0, nums, &mut cur, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm(mut v: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        for s in &mut v {
            s.sort();
        }
        v.sort();
        v
    }

    #[test]
    fn all_subsets() {
        let got = norm(subsets(&[1, 2, 3]));
        assert_eq!(
            got,
            norm(vec![
                vec![],
                vec![1],
                vec![2],
                vec![3],
                vec![1, 2],
                vec![1, 3],
                vec![2, 3],
                vec![1, 2, 3],
            ])
        );
    }
}