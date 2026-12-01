//! Lab 08-02 — Brute-force cosine top-k
//!
//! **WHY:** Correctness baseline: score all vectors. ANN is an approximation of this.
//! **WORKED EXAMPLE:** query near [1,0] returns that id first.
//! **HARD MODE:** Wipe; add batch queries; teach when brute force wins.

use crate::lab_08_01_embedding_store::EmbeddingStore;

pub fn cosine(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let nb = b.iter().map(|y| y * y).sum::<f64>().sqrt();
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na * nb)
}

pub fn top_k(store: &EmbeddingStore, query: &[f64], k: usize) -> Vec<(String, f64)> {
    let mut scored: Vec<(String, f64)> = store
        .items()
        .map(|(id, vec)| (id.clone(), cosine(query, vec)))
        .collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    scored.truncate(k);
    scored
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cosine_topk() {
        let mut s = EmbeddingStore::new(2);
        s.upsert("x", &[1.0, 0.0]);
        s.upsert("y", &[0.0, 1.0]);
        s.upsert("z", &[0.9, 0.1]);
        assert_eq!(cosine(&[1.0, 0.0], &[1.0, 0.0]), 1.0);
        let hits = top_k(&s, &[1.0, 0.0], 2);
        assert_eq!(hits[0].0, "x");
        assert_eq!(hits[1].0, "z");
    }
}
