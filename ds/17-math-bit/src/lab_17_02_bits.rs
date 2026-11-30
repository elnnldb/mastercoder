//! Lab 17-02 — Bit tricks
//!
//! **Why this matters:** Low-level bit identities show up in permissions, flags, XOR puzzles,
//! and compressed set representations.
//!
//! **Worked example:** `single_number` XOR cancels pairs → lone value remains.
//!
//! **Complexity:** All operations `O(n)` on word size or array length, `O(1)` extra space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn is_power_of_two(n: u32) -> bool {
    n != 0 && n & (n - 1) == 0
}

pub fn popcount(n: u32) -> u32 {
    n.count_ones()
}

/// Single number that appears once; all others twice.
pub fn single_number(nums: &[i32]) -> i32 {
    nums.iter().fold(0, |acc, &x| acc ^ x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits() {
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(16));
        assert!(!is_power_of_two(0));
        assert!(!is_power_of_two(12));
        assert_eq!(popcount(0b1011), 3);
        assert_eq!(single_number(&[4, 1, 2, 1, 2]), 4);
    }
}