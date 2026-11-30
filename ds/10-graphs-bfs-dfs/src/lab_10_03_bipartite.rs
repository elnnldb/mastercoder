//! Lab 10-03 — Is bipartite? (undirected)
//!
//! **Why this matters:** Bipartite testing is 2-coloring — foundational for matching,
//! conflict graphs, and odd-cycle detection.
//!
//! **Worked example:** Square 0-1-2-3-0 is bipartite; triangle is not (odd cycle).
//!
//! **Complexity:** `O(n + m)` BFS/DFS coloring.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::collections::VecDeque;

pub fn is_bipartite(n: usize, edges: &[(usize, usize)]) -> bool {
    let mut adj = vec![vec![]; n];
    for &(u, v) in edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    let mut color = vec![-1i8; n];
    for start in 0..n {
        if color[start] != -1 {
            continue;
        }
        color[start] = 0;
        let mut q = VecDeque::from([start]);
        while let Some(u) = q.pop_front() {
            for &v in &adj[u] {
                if color[v] == -1 {
                    color[v] = 1 - color[u];
                    q.push_back(v);
                } else if color[v] == color[u] {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colorable() {
        assert!(is_bipartite(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]));
        assert!(!is_bipartite(3, &[(0, 1), (1, 2), (2, 0)]));
    }
}