//! Lab 11-01 — Dijkstra (non-negative weights)
//!
//! **Why this matters:** Dijkstra is the default shortest path on sparse non-negative graphs;
//! priority queue relaxation is the pattern behind many routing systems.
//!
//! **Worked example:** From node 0 in the test graph, dist to 1 is 4 via 0→2→1 not direct 10.
//!
//! **Complexity:** `O((n + m) log n)` with binary heap; `O(n)` dist array.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// edges: (u, v, w) directed. Return dist from src; unreachable = i64::MAX.
pub fn dijkstra(n: usize, edges: &[(usize, usize, i64)], src: usize) -> Vec<i64> {
    let mut adj = vec![vec![]; n];
    for &(u, v, w) in edges {
        adj[u].push((v, w));
    }
    let mut dist = vec![i64::MAX; n];
    dist[src] = 0;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0i64, src)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = d + w;
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest() {
        let d = dijkstra(
            5,
            &[(0, 1, 10), (0, 2, 3), (2, 1, 1), (1, 3, 2), (2, 3, 8), (3, 4, 7)],
            0,
        );
        assert_eq!(d, vec![0, 4, 3, 6, 13]);
    }
}