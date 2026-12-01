//! Lab 02-02 — Cycle detection & middle (index-based ring for cycle tests)
//!
//! For cycle detection without Rc, use a Vec-backed graph of next indices.
//! `next[i]` is the successor of node i, or None if terminal.
//!
//! **Why this matters:** Floyd's tortoise/hare detects cycles without extra memory — same idea
//! underlies duplicate detection and happy-number tricks.
//!
//! **Worked example:** `0→1→2→1`: slow and fast meet inside the cycle → `true`.
//!
//! **Complexity:** Floyd `O(n)` time, `O(1)` space; middle two-pointer `O(n)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Floyd: true if following `next` from 0 eventually cycles.
pub fn has_cycle(next: &[Option<usize>]) -> bool {
    if next.is_empty() {
        return false;
    }
    let mut slow = 0usize;
    let mut fast = 0usize;
    loop {
        slow = match next.get(slow).and_then(|x| *x) {
            Some(i) => i,
            None => return false,
        };
        fast = match next.get(fast).and_then(|x| *x) {
            Some(f) => match next.get(f).and_then(|x| *x) {
                Some(ff) => ff,
                None => return false,
            },
            None => return false,
        };
        if slow == fast {
            return true;
        }
    }
}

/// Return middle value of singly-linked values (lower mid if even length).
/// Implemented on a slice for simplicity: middle of `xs`.
pub fn middle_value(xs: &[i32]) -> Option<i32> {
    if xs.is_empty() {
        return None;
    }
    let mut slow = 0usize;
    let mut fast = 0usize;
    // Advance slow once per two fast steps while another fast step remains — lower mid on even length.
    while fast + 2 < xs.len() {
        slow += 1;
        fast += 2;
    }
    Some(xs[slow])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles() {
        // 0→1→2→1
        assert!(has_cycle(&[Some(1), Some(2), Some(1)]));
        // 0→1→2→None
        assert!(!has_cycle(&[Some(1), Some(2), None]));
        assert!(!has_cycle(&[]));
    }

    #[test]
    fn middle() {
        assert_eq!(middle_value(&[1, 2, 3, 4, 5]), Some(3));
        assert_eq!(middle_value(&[1, 2, 3, 4]), Some(2));
        assert_eq!(middle_value(&[]), None);
    }
}