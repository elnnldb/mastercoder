//! Lab 14-02 — Jump game
//!
//! **Why this matters:** Jump games teach farthest-reachable greedy vs BFS layering for
//! minimum hops — both show up in grid and array reachability.
//!
//! **Worked example:** `[2,3,1,1,4]` → reachable with 2 jumps (0→1→4).
//!
//! **Complexity:** `O(n)` time, `O(1)` space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn can_jump(nums: &[i32]) -> bool {
    let mut farthest = 0usize;
    for (i, &jump) in nums.iter().enumerate() {
        if i > farthest {
            return false;
        }
        farthest = farthest.max(i + jump as usize);
    }
    farthest >= nums.len().saturating_sub(1)
}

pub fn jump_min(nums: &[i32]) -> i32 {
    if nums.len() <= 1 {
        return 0;
    }
    let mut jumps = 0i32;
    let mut cur_end = 0usize;
    let mut farthest = 0usize;
    for (i, &jump) in nums.iter().enumerate() {
        farthest = farthest.max(i + jump as usize);
        if i == cur_end {
            jumps += 1;
            cur_end = farthest;
            if cur_end >= nums.len() - 1 {
                break;
            }
        }
    }
    jumps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jumps() {
        assert!(can_jump(&[2, 3, 1, 1, 4]));
        assert!(!can_jump(&[3, 2, 1, 0, 4]));
        assert_eq!(jump_min(&[2, 3, 1, 1, 4]), 2);
    }
}