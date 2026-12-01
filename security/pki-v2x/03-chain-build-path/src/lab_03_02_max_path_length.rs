//! Lab 03-02 — Max path length
//!
//! **WHY:** pathLenConstraint stops unbounded intermediate chains.
//! **WORKED EXAMPLE:** Count intermediates (exclude leaf+root); reject if > max.
//! **HARD MODE:** Wipe; rebuild PathLenGate alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathLenError {
    TooLong { intermediates: usize, max: usize },
    Empty,
}

/// `chain_len` includes leaf + intermediates + root.
pub fn check_path_len(chain_len: usize, max_intermediates: usize) -> Result<(), PathLenError> {
    if chain_len == 0 {
        return Err(PathLenError::Empty);
    }
    let intermediates = chain_len.saturating_sub(2); // leaf + root
    if intermediates > max_intermediates {
        Err(PathLenError::TooLong {
            intermediates,
            max: max_intermediates,
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn within_limit() {
        // leaf + 1 inter + root = 3 → 1 intermediate
        assert!(check_path_len(3, 1).is_ok());
    }

    #[test]
    fn exceeds() {
        assert_eq!(
            check_path_len(5, 1),
            Err(PathLenError::TooLong {
                intermediates: 3,
                max: 1
            })
        );
    }
}
