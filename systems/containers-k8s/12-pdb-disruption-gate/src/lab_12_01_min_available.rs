//! Lab 12-01 — Min available
//!
//! **WHY:** PDB can express an absolute minAvailable count.
//! **WORKED EXAMPLE:** Parse / validate minAvailable against total.
//! **HARD MODE:** Wipe; rebuild min_available checks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdbError {
    ZeroTotal,
    MinAboveTotal,
}

pub fn validate_min_available(min_available: u32, total_pods: u32) -> Result<(), PdbError> {
    if total_pods == 0 {
        return Err(PdbError::ZeroTotal);
    }
    if min_available > total_pods {
        return Err(PdbError::MinAboveTotal);
    }
    Ok(())
}

pub fn healthy_meets_floor(healthy: u32, min_available: u32) -> bool {
    healthy >= min_available
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_bounds() {
        assert!(validate_min_available(3, 5).is_ok());
        assert_eq!(validate_min_available(6, 5), Err(PdbError::MinAboveTotal));
        assert_eq!(validate_min_available(0, 0), Err(PdbError::ZeroTotal));
    }

    #[test]
    fn floor_check() {
        assert!(healthy_meets_floor(3, 3));
        assert!(!healthy_meets_floor(2, 3));
    }
}
