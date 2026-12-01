//! Lab 07-01 — Cosine-like score on toy vectors
//!
//! **WHY:** RAG ranking uses similarity; host-test with tiny f32 vectors.
//! **WORKED EXAMPLE:** Cosine similarity (dot / (||a|| ||b||)).
//! **HARD MODE:** Wipe; rebuild cosine.

pub fn dot(a: &[f32], b: &[f32]) -> Option<f32> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    Some(a.iter().zip(b).map(|(x, y)| x * y).sum())
}

pub fn norm(v: &[f32]) -> f32 {
    v.iter().map(|x| x * x).sum::<f32>().sqrt()
}

pub fn cosine(a: &[f32], b: &[f32]) -> Option<f32> {
    let d = dot(a, b)?;
    let na = norm(a);
    let nb = norm(b);
    if na == 0.0 || nb == 0.0 {
        return None;
    }
    Some(d / (na * nb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_is_one() {
        let v = [1.0, 0.0, 0.0];
        let s = cosine(&v, &v).unwrap();
        assert!((s - 1.0).abs() < 1e-5);
    }

    #[test]
    fn orthogonal_is_zero() {
        let a = [1.0, 0.0];
        let b = [0.0, 1.0];
        let s = cosine(&a, &b).unwrap();
        assert!(s.abs() < 1e-5);
    }

    #[test]
    fn dim_mismatch() {
        assert!(cosine(&[1.0], &[1.0, 2.0]).is_none());
    }
}
