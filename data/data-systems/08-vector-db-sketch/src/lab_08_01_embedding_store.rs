//! Lab 08-01 — Embedding store
//!
//! **WHY:** Vector DBs are ID → embedding maps with metadata — start there before ANN magic.
//! **WORKED EXAMPLE:** upsert two vectors; fetch by id; count.
//! **HARD MODE:** Wipe; add namespace partitioning; teach dimension checks.

use std::collections::HashMap;

pub struct EmbeddingStore {
    pub dim: usize,
    vecs: HashMap<String, Vec<f64>>,
}

impl EmbeddingStore {
    pub fn new(dim: usize) -> Self { Self { dim, vecs: HashMap::new() } }
    pub fn upsert(&mut self, doc_id: &str, vector: &[f64]) {
        assert_eq!(vector.len(), self.dim, "dim mismatch");
        self.vecs.insert(doc_id.to_string(), vector.to_vec());
    }
    pub fn get(&self, doc_id: &str) -> Option<Vec<f64>> {
        self.vecs.get(doc_id).cloned()
    }
    pub fn len(&self) -> usize { self.vecs.len() }
    pub fn is_empty(&self) -> bool { self.vecs.is_empty() }
    pub fn items(&self) -> impl Iterator<Item = (&String, &Vec<f64>)> {
        self.vecs.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn store() {
        let mut s = EmbeddingStore::new(3);
        s.upsert("a", &[1.0, 0.0, 0.0]);
        s.upsert("b", &[0.0, 1.0, 0.0]);
        assert_eq!(s.len(), 2);
        assert_eq!(s.get("a"), Some(vec![1.0, 0.0, 0.0]));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.upsert("c", &[1.0, 2.0])));
        assert!(r.is_err());
    }
}
