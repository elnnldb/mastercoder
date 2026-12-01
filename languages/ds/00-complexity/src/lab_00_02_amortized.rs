//! Lab 00-02 — Amortized Vec growth accounting
//!
//! **Why this matters:** A single `push` can trigger an expensive reallocation, yet
//! a sequence of pushes stays cheap on average when capacity doubles. Knowing that
//! accounting prevents mistaking worst-case spikes for bad design.
//!
//! **Worked example:** 5 pushes with doubling from cap 0 → realloc copies
//! 0 + 1 + 2 + 4 = 7 element moves; final length 5, capacity 8.
//!
//! **Complexity:** Simulating n pushes is `O(n log n)` counting copies; amortized per push is `O(1)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Simulate Vec capacity doubling starting at cap=0.
/// For `pushes` appends, return (final_len, final_cap, total_copies)
/// where total_copies counts element moves during reallocs
/// (each reallocation of size c copies c elements).
pub fn simulate_doubling_growth(pushes: usize) -> (usize, usize, usize) {
    let mut len = 0usize;
    let mut cap = 0usize;
    let mut total_copies = 0usize;

    for _ in 0..pushes {
        if len == cap {
            // Vec growth: first allocation goes 0 → 1; then double.
            total_copies += cap;
            cap = if cap == 0 { 1 } else { cap * 2 };
        }
        len += 1;
    }
    (len, cap, total_copies)
}

/// True if average copies per push for `n` pushes is < 2.0
/// (classic doubling amortized bound is < 2).
pub fn amortized_copies_under_two(n: usize) -> bool {
    if n == 0 {
        return true;
    }
    let (_, _, copies) = simulate_doubling_growth(n);
    (copies as f64) / (n as f64) < 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_path() {
        // 0→1→2→4→8 for 5 pushes: copies 0+1+2+4 = 7
        assert_eq!(simulate_doubling_growth(5), (5, 8, 7));
        assert_eq!(simulate_doubling_growth(1), (1, 1, 0));
        assert_eq!(simulate_doubling_growth(0), (0, 0, 0));
    }

    #[test]
    fn amortized_bound() {
        assert!(amortized_copies_under_two(1024));
        assert!(amortized_copies_under_two(1));
    }
}