//! Lab 07-02 — Top-k retrieve
//!
//! **WHY:** Return the k nearest chunks by similarity score.
//! **WORKED EXAMPLE:** Score all docs, sort desc, take k.
//! **HARD MODE:** Wipe; rebuild top_k.

pub fn cosine(a: &[f32], b: &[f32]) -> Option<f32> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 {
        return None;
    }
    Some(dot / (na * nb))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub id: String,
    pub score: f32,
}

pub fn top_k(query: &[f32], docs: &[(String, Vec<f32>)], k: usize) -> Vec<Hit> {
    let mut hits: Vec<Hit> = docs
        .iter()
        .filter_map(|(id, v)| {
            cosine(query, v).map(|score| Hit {
                id: id.clone(),
                score,
            })
        })
        .collect();
    hits.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    hits.truncate(k);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_closest_first() {
        let q = vec![1.0, 0.0];
        let docs = vec![
            ("far".into(), vec![0.0, 1.0]),
            ("near".into(), vec![0.9, 0.1]),
            ("mid".into(), vec![0.5, 0.5]),
        ];
        let hits = top_k(&q, &docs, 2);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].id, "near");
        assert!(hits[0].score >= hits[1].score);
    }

    #[test]
    fn k_zero() {
        assert!(top_k(&[1.0], &[("a".into(), vec![1.0])], 0).is_empty());
    }
}
