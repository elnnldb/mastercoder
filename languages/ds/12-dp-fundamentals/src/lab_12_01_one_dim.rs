//! Lab 12-01 — 1D DP
//!
//! **Why this matters:** One-dimensional DP encodes "best so far" recurrences — stairs, house robber,
//! coin change — the entry point before 2D tables.
//!
//! **Worked example:** climb(5) fibonacci-like → 8 ways; rob linear street → skip adjacent houses.
//!
//! **Complexity:** Each `O(n)` or `O(n · coins)` time, `O(n)` space (often compressible to O(1)).
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn climb_stairs(n: i32) -> i32 {
    let n = n as usize;
    if n <= 2 {
        return n as i32;
    }
    let (mut a, mut b) = (1i32, 2);
    for _ in 3..=n {
        let c = a + b;
        a = b;
        b = c;
    }
    b
}

/// Max sum of non-adjacent houses.
pub fn rob(nums: &[i32]) -> i32 {
    let mut prev2 = 0i32;
    let mut prev1 = 0i32;
    for &x in nums {
        let cur = prev1.max(prev2 + x);
        prev2 = prev1;
        prev1 = cur;
    }
    prev1
}

/// Fewest coins to make amount; -1 if impossible. coins positive.
pub fn coin_change(coins: &[i32], amount: i32) -> i32 {
    if amount < 0 {
        return -1;
    }
    let amt = amount as usize;
    let mut dp = vec![i32::MAX; amt + 1];
    dp[0] = 0;
    for a in 1..=amt {
        for &c in coins {
            if c as usize <= a && dp[a - c as usize] != i32::MAX {
                dp[a] = dp[a].min(dp[a - c as usize] + 1);
            }
        }
    }
    if dp[amt] == i32::MAX {
        -1
    } else {
        dp[amt]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_d() {
        assert_eq!(climb_stairs(3), 3);
        assert_eq!(climb_stairs(5), 8);
        assert_eq!(rob(&[2, 7, 9, 3, 1]), 12);
        assert_eq!(coin_change(&[1, 2, 5], 11), 3);
        assert_eq!(coin_change(&[2], 3), -1);
    }
}