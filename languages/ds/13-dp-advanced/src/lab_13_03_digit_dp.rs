//! Lab 13-03 — Count integers in [0, n] whose digit sum equals target
//!
//! **Why this matters:** Digit DP counts structured numbers under bounds — license plates,
//! digit sums, and constraint-heavy counting problems.
//!
//! **Worked example:** n=20, target=2 → 2, 11, 20 → count 3.
//!
//! **Complexity:** `O(log n · target · states)` for typical implementations.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Count x in [0, n] with digit sum equal to `target`.
pub fn count_digit_sum(n: i32, target: i32) -> i32 {
    if n < 0 || target < 0 {
        return 0;
    }
    let digits: Vec<i32> = n
        .to_string()
        .chars()
        .map(|c| c.to_digit(10).unwrap() as i32)
        .collect();

    fn dfs(
        pos: usize,
        tight: bool,
        sum: i32,
        target: i32,
        digits: &[i32],
        memo: &mut std::collections::HashMap<(usize, bool, i32), i32>,
    ) -> i32 {
        if sum > target {
            return 0;
        }
        if pos == digits.len() {
            return if sum == target { 1 } else { 0 };
        }
        let key = (pos, tight, sum);
        if let Some(&v) = memo.get(&key) {
            return v;
        }
        let limit = if tight { digits[pos] } else { 9 };
        let mut total = 0i32;
        for d in 0..=limit {
            total += dfs(
                pos + 1,
                tight && d == limit,
                sum + d,
                target,
                digits,
                memo,
            );
        }
        memo.insert(key, total);
        total
    }

    let mut memo = std::collections::HashMap::new();
    dfs(0, true, 0, target, &digits, &mut memo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_sum() {
        // 0..20 with digit sum 2: 2,11,20 → 3
        assert_eq!(count_digit_sum(20, 2), 3);
        assert_eq!(count_digit_sum(10, 1), 2); // 1,10
        assert_eq!(count_digit_sum(0, 0), 1);
    }
}