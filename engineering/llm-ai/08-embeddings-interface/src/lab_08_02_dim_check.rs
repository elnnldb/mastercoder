//! Lab 08-02 — Embedding dimension check
//!
//! **WHY:** Mixing dims silently corrupts RAG indexes.
//! **WORKED EXAMPLE:** Assert all vectors share expected dim.
//! **HARD MODE:** Wipe; rebuild check_dims.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DimError {
    Empty,
    Mismatch { expected: usize, got: usize, index: usize },
}

pub fn check_dims(expected: usize, vectors: &[Vec<f32>]) -> Result<(), DimError> {
    if vectors.is_empty() {
        return Err(DimError::Empty);
    }
    for (i, v) in vectors.iter().enumerate() {
        if v.len() != expected {
            return Err(DimError::Mismatch {
                expected,
                got: v.len(),
                index: i,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_match() {
        assert!(check_dims(3, &[vec![1.0, 2.0, 3.0], vec![0.0, 0.0, 1.0]]).is_ok());
    }

    #[test]
    fn mismatch() {
        assert_eq!(
            check_dims(2, &[vec![1.0, 2.0], vec![1.0]]),
            Err(DimError::Mismatch {
                expected: 2,
                got: 1,
                index: 1
            })
        );
    }

    #[test]
    fn empty() {
        assert_eq!(check_dims(8, &[]), Err(DimError::Empty));
    }
}
