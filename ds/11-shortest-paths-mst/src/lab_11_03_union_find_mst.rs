//! Lab 11-03 — Union-Find + Kruskal MST weight
//!
//! **Why this matters:** Union-find makes Kruskal's MST almost linear; same structure merges
//! accounts, pixels, and dynamic connectivity queries.
//!
//! **Worked example:** Sort edges by weight, union if endpoints disconnected → total MST weight 7 on test graph.
//!
//! **Complexity:** Kruskal `O(m log m)` sort; UF almost `O(α(n))` per op.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    /// Returns true if merged (were disconnected).
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.rank[ra] < self.rank[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        if self.rank[ra] == self.rank[rb] {
            self.rank[ra] += 1;
        }
        true
    }
}

/// Undirected MST total weight; None if disconnected.
pub fn mst_weight(n: usize, edges: &[(usize, usize, i64)]) -> Option<i64> {
    let mut sorted: Vec<_> = edges.to_vec();
    sorted.sort_by_key(|&(_, _, w)| w);
    let mut uf = UnionFind::new(n);
    let mut used = 0usize;
    let mut total = 0i64;
    for &(u, v, w) in &sorted {
        if uf.union(u, v) {
            total += w;
            used += 1;
        }
    }
    if used == n - 1 && n > 0 {
        Some(total)
    } else if n == 0 {
        Some(0)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uf_mst() {
        let mut uf = UnionFind::new(3);
        assert!(uf.union(0, 1));
        assert!(!uf.union(0, 1));
        assert_eq!(uf.find(0), uf.find(1));
        assert_eq!(
            mst_weight(4, &[(0, 1, 1), (1, 2, 2), (0, 2, 3), (2, 3, 4)]),
            Some(7)
        );
        assert_eq!(mst_weight(3, &[(0, 1, 1)]), None);
    }
}