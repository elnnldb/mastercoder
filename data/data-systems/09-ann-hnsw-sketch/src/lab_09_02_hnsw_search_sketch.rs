//! Lab 09-02 — Greedy graph search sketch
//!
//! **WHY:** HNSW search is multi-layer greedy walk — this is the 1-layer teaching core.
//! **WORKED EXAMPLE:** start at far node; walk to nearer neighbors until local optimum.
//! **HARD MODE:** Wipe; add beam search (ef); teach approx recall tradeoffs.

use crate::lab_09_01_graph_neighbors::{dist, KnnGraph};

pub fn greedy_search(graph: &KnnGraph, query: &[f64], entry: &str) -> String {
    let mut current = entry.to_string();
    loop {
        let mut best = current.clone();
        let mut best_d = dist(query, &graph.points[&current]);
        if let Some(nids) = graph.neighbors.get(&current) {
            for nid in nids {
                let d = dist(query, &graph.points[nid]);
                if d < best_d {
                    best = nid.clone();
                    best_d = d;
                }
            }
        }
        if best == current {
            return current;
        }
        current = best;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn greedy() {
        let mut g = KnnGraph::new(2);
        g.add("a", &[0.0]);
        g.add("b", &[1.0]);
        g.add("c", &[2.0]);
        assert_eq!(greedy_search(&g, &[0.1], "c"), "a");
    }
}

