//! Lab 10-01 — Connected components (undirected)
//!
//! **Why this matters:** Components and BFS distances are the graph primitives for isolation,
//! reachability, and social-network clustering.
//!
//! **Worked example:** 5 nodes, edges (0,1)(1,2) and (3,4) → 2 components; BFS from 0 → distances `[0,1,2,1]`.
//!
//! **Complexity:** `O(n + m)` time and space for adjacency + visits.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::collections::VecDeque;

/// `n` nodes 0..n-1, undirected edges. Return component count.
pub fn count_components(n: usize, edges: &[(usize, usize)]) -> usize {
    let mut adj = vec![vec![]; n];
    for &(u, v) in edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    let mut seen = vec![false; n];
    let mut comps = 0usize;
    for i in 0..n {
        if seen[i] {
            continue;
        }
        comps += 1;
        let mut stack = vec![i];
        seen[i] = true;
        while let Some(u) = stack.pop() {
            for &v in &adj[u] {
                if !seen[v] {
                    seen[v] = true;
                    stack.push(v);
                }
            }
        }
    }
    comps
}

/// BFS distances from `src`; unreachable = -1.
pub fn bfs_distances(n: usize, edges: &[(usize, usize)], src: usize) -> Vec<i32> {
    let mut adj = vec![vec![]; n];
    for &(u, v) in edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    let mut dist = vec![-1; n];
    let mut q = VecDeque::new();
    dist[src] = 0;
    q.push_back(src);
    while let Some(u) = q.pop_front() {
        for &v in &adj[u] {
            if dist[v] == -1 {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comps_and_dist() {
        assert_eq!(count_components(5, &[(0, 1), (1, 2), (3, 4)]), 2);
        assert_eq!(
            bfs_distances(4, &[(0, 1), (1, 2), (3, 0)], 0),
            vec![0, 1, 2, 1]
        );
    }
}