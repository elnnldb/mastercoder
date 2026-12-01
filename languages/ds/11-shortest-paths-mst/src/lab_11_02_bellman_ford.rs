//! Lab 11-02 — Bellman-Ford; Err if negative cycle reachable from src
//!
//! **Why this matters:** Bellman-Ford handles negative edges and detects negative cycles —
//! needed for currency arbitrage and difference constraints.
//!
//! **Worked example:** Edges include (1,2,-1); relax n-1 times yields dist[2]=0 from src 0.
//!
//! **Complexity:** `O(n m)` relaxations; space `O(n)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Shortest paths from `src`, or error if a negative cycle is reachable.
pub fn bellman_ford(
    n: usize,
    edges: &[(usize, usize, i64)],
    src: usize,
) -> Result<Vec<i64>, ()> {
    let mut dist = vec![i64::MAX; n];
    dist[src] = 0;
    for _ in 0..n - 1 {
        let mut updated = false;
        for &(u, v, w) in edges {
            if dist[u] == i64::MAX {
                continue;
            }
            let nd = dist[u] + w;
            if nd < dist[v] {
                dist[v] = nd;
                updated = true;
            }
        }
        if !updated {
            break;
        }
    }
    for &(u, v, w) in edges {
        if dist[u] != i64::MAX && dist[u] + w < dist[v] {
            return Err(());
        }
    }
    Ok(dist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bf() {
        let d = bellman_ford(3, &[(0, 1, 1), (1, 2, -1), (0, 2, 4)], 0).unwrap();
        assert_eq!(d[2], 0);
        assert!(bellman_ford(2, &[(0, 1, 1), (1, 0, -2)], 0).is_err());
    }
}