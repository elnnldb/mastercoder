//! Lab 03-02 — Next greater element
//!
//! **Why this matters:** Monotonic stacks answer "next greater/smaller" in linear time by
//! popping indices that can never be answers once a bigger element arrives.
//!
//! **Worked example:** `[2,1,2,4,3]` — stack holds decreasing values; at 4, pop 2 and 3 → NGE for index 2 and 4 is 4.
//!
//! **Complexity:** `O(n)` time per array, `O(n)` stack space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// For each nums[i], next greater element to the right, or -1.
pub fn next_greater(nums: &[i32]) -> Vec<i32> {
    let mut out = vec![-1; nums.len()];
    let mut stack: Vec<usize> = Vec::new(); // indices with decreasing nums[i]
    for i in 0..nums.len() {
        while let Some(&top) = stack.last() {
            if nums[top] < nums[i] {
                out[stack.pop().unwrap()] = nums[i];
            } else {
                break;
            }
        }
        stack.push(i);
    }
    out
}

/// Daily temperatures: days until a warmer day; 0 if none. Same length as `t`.
pub fn daily_temperatures(t: &[i32]) -> Vec<i32> {
    let mut out = vec![0; t.len()];
    let mut stack: Vec<usize> = Vec::new();
    for i in 0..t.len() {
        while let Some(&top) = stack.last() {
            if t[top] < t[i] {
                let j = stack.pop().unwrap();
                out[j] = (i - j) as i32;
            } else {
                break;
            }
        }
        stack.push(i);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greater() {
        assert_eq!(next_greater(&[2, 1, 2, 4, 3]), vec![4, 2, 4, -1, -1]);
    }

    #[test]
    fn temps() {
        assert_eq!(
            daily_temperatures(&[73, 74, 75, 71, 69, 72, 76, 73]),
            vec![1, 1, 4, 2, 1, 1, 0, 0]
        );
    }
}