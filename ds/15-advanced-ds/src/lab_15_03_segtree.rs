//! Lab 15-03 — Segment tree range sum + point update
//!
//! **Why this matters:** Segment trees generalize Fenwick to range updates and non-invertible
//! combines (min, max, gcd) with the same `O(log n)` discipline.
//!
//! **Worked example:** Array `[1,3,5,7,9,11]` → query `[1,3]` = 15; point set index 1 to 10 → query 22.
//!
//! **Complexity:** build `O(n)`; update/query `O(log n)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub struct SegTree {
    data: Vec<i64>,
    n: usize,
}

impl SegTree {
    pub fn from_slice(a: &[i64]) -> Self {
        let n = a.len();
        let mut tree = vec![0i64; 4 * n.max(1)];
        if n > 0 {
            Self::build(&mut tree, a, 1, 0, n - 1);
        }
        Self { data: tree, n }
    }

    fn build(tree: &mut [i64], a: &[i64], node: usize, l: usize, r: usize) {
        if l == r {
            tree[node] = a[l];
            return;
        }
        let mid = (l + r) / 2;
        Self::build(tree, a, node * 2, l, mid);
        Self::build(tree, a, node * 2 + 1, mid + 1, r);
        tree[node] = tree[node * 2] + tree[node * 2 + 1];
    }

    pub fn update(&mut self, i: usize, val: i64) {
        if self.n == 0 {
            return;
        }
        Self::upd(&mut self.data, 1, 0, self.n - 1, i, val);
    }

    fn upd(tree: &mut [i64], node: usize, l: usize, r: usize, idx: usize, val: i64) {
        if l == r {
            tree[node] = val;
            return;
        }
        let mid = (l + r) / 2;
        if idx <= mid {
            Self::upd(tree, node * 2, l, mid, idx, val);
        } else {
            Self::upd(tree, node * 2 + 1, mid + 1, r, idx, val);
        }
        tree[node] = tree[node * 2] + tree[node * 2 + 1];
    }

    /// Sum of inclusive range [l, r].
    pub fn query(&self, l: usize, r: usize) -> i64 {
        if self.n == 0 {
            return 0;
        }
        Self::qry(&self.data, 1, 0, self.n - 1, l, r)
    }

    fn qry(tree: &[i64], node: usize, l: usize, r: usize, ql: usize, qr: usize) -> i64 {
        if qr < l || ql > r {
            return 0;
        }
        if ql <= l && r <= qr {
            return tree[node];
        }
        let mid = (l + r) / 2;
        Self::qry(tree, node * 2, l, mid, ql, qr)
            + Self::qry(tree, node * 2 + 1, mid + 1, r, ql, qr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seg() {
        let mut st = SegTree::from_slice(&[1, 3, 5, 7, 9, 11]);
        assert_eq!(st.query(1, 3), 15);
        st.update(1, 10);
        assert_eq!(st.query(1, 3), 22);
    }
}