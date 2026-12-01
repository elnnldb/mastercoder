//! Lab 15-02 — Fenwick tree (1-indexed internally OK)
//!
//! **Why this matters:** Fenwick trees support point update + prefix sum in `O(log n)` with
//! tiny constant factors — great for dynamic frequency tables.
//!
//! **Worked example:** After building `[1..5]`, `sum_range(1,3)=9`; add 7 at index 2 → range becomes 16.
//!
//! **Complexity:** update/query `O(log n)`; space `O(n)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub struct Fenwick {
    bit: Vec<i64>,
    n: usize,
}

impl Fenwick {
    pub fn new(n: usize) -> Self {
        Self {
            bit: vec![0; n + 1],
            n,
        }
    }

    /// Add `delta` at 0-based index i.
    pub fn add(&mut self, i: usize, delta: i64) {
        let mut idx = i + 1;
        while idx <= self.n {
            self.bit[idx] += delta;
            idx += idx & idx.wrapping_neg();
        }
    }

    /// Prefix sum of [0..=i] inclusive; i may be 0-based. If empty, define sum_to(-1)=0 via sum_range.
    pub fn sum_prefix(&self, i: usize) -> i64 {
        let mut idx = i + 1;
        let mut sum = 0i64;
        while idx > 0 {
            sum += self.bit[idx];
            idx -= idx & idx.wrapping_neg();
        }
        sum
    }

    pub fn sum_range(&self, l: usize, r: usize) -> i64 {
        if r + 1 == 0 {
            return 0;
        }
        self.sum_prefix(r) - if l == 0 { 0 } else { self.sum_prefix(l - 1) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit() {
        let mut f = Fenwick::new(5);
        for (i, v) in [1, 2, 3, 4, 5].into_iter().enumerate() {
            f.add(i, v);
        }
        assert_eq!(f.sum_prefix(4), 15);
        assert_eq!(f.sum_range(1, 3), 9);
        f.add(2, 7);
        assert_eq!(f.sum_range(1, 3), 16);
    }
}