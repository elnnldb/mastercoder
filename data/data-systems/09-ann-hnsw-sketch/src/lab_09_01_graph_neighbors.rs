//! Lab 09-01 — K-NN graph sketch
//!
//! **WHY:** Graph ANN stores neighbor links — search walks edges instead of all points.
//! **WORKED EXAMPLE:** build graph of 3 points; neighbors of origin include closest.
//! **HARD MODE:** Wipe; vary M; teach connectivity vs memory.

use std::collections::HashMap;

pub fn dist(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt()
}

pub struct KnnGraph {
    pub m: usize,
    pub points: HashMap<String, Vec<f64>>,
    pub neighbors: HashMap<String, Vec<String>>,
}

impl KnnGraph {
    pub fn new(m: usize) -> Self {
        Self { m, points: HashMap::new(), neighbors: HashMap::new() }
    }
    pub fn add(&mut self, doc_id: &str, vec: &[f64]) {
        self.points.insert(doc_id.to_string(), vec.to_vec());
        let ids: Vec<String> = self.points.keys().cloned().collect();
        for pid in ids {
            let mut others: Vec<String> = self.points.keys().filter(|o| *o != &pid).cloned().collect();
            others.sort_by(|a, b| {
                dist(&self.points[&pid], &self.points[a])
                    .partial_cmp(&dist(&self.points[&pid], &self.points[b]))
                    .unwrap()
            });
            others.truncate(self.m);
            self.neighbors.insert(pid, others);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph() {
        let mut g = KnnGraph::new(1);
        g.add("a", &[0.0, 0.0]);
        g.add("b", &[1.0, 0.0]);
        g.add("c", &[10.0, 0.0]);
        assert_eq!(g.neighbors["a"], vec!["b".to_string()]);
        assert_eq!(g.neighbors["c"], vec!["b".to_string()]);
    }
}

