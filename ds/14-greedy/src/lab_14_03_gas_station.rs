//! Lab 14-03 — Gas station circuit start index or -1
//!
//! **Why this matters:** The tank-never-negative merge proves a unique start when total gas ≥ total cost —
//! classic one-pass greedy with cumulative slack.
//!
//! **Worked example:** LeetCode sample gas/cost → viable start index 3.
//!
//! **Complexity:** `O(n)` time, `O(1)` space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub fn can_complete_circuit(gas: &[i32], cost: &[i32]) -> i32 {
    let n = gas.len();
    let mut total = 0i32;
    let mut tank = 0i32;
    let mut start = 0i32;
    for i in 0..n {
        let diff = gas[i] - cost[i];
        total += diff;
        tank += diff;
        if tank < 0 {
            start = (i + 1) as i32;
            tank = 0;
        }
    }
    if total < 0 {
        -1
    } else {
        start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circuit() {
        assert_eq!(
            can_complete_circuit(&[1, 2, 3, 4, 5], &[3, 4, 5, 1, 2]),
            3
        );
        assert_eq!(
            can_complete_circuit(&[2, 3, 4], &[3, 4, 3]),
            -1
        );
    }
}