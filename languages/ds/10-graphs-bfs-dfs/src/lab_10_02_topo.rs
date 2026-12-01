//! Lab 10-02 — Topological sort (Kahn). Return None if cycle.
//!
//! **Why this matters:** Topo order schedules dependencies (builds, courses, tasks).
//! Kahn's algorithm exposes cycles when in-degree never hits zero.
//!
//! **Worked example:** DAG 0→1,0→2,1→3,2→3 → valid order `[0,1,2,3]` (any with constraints OK).
//!
//! **Complexity:** `O(n + m)` time and space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::collections::VecDeque;

pub fn topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut adj = vec![vec![]; n];
    let mut indeg = vec![0usize; n];
    for &(u, v) in edges {
        adj[u].push(v);
        indeg[v] += 1;
    }
    let mut q = VecDeque::new();
    for i in 0..n {
        if indeg[i] == 0 {
            q.push_back(i);
        }
    }
    let mut order = Vec::with_capacity(n);
    while let Some(u) = q.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }
    if order.len() == n {
        Some(order)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topo() {
        let order = topo_sort(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
        let pos: Vec<_> = {
            let mut p = vec![0; 4];
            for (i, &v) in order.iter().enumerate() {
                p[v] = i;
            }
            p
        };
        assert!(pos[0] < pos[1] && pos[0] < pos[2] && pos[1] < pos[3] && pos[2] < pos[3]);
        assert!(topo_sort(2, &[(0, 1), (1, 0)]).is_none());
    }
}