//! Lab 10-02 — Clamp min/max
//!
//! **WHY:** HPA never goes below minReplicas or above maxReplicas.
//! **WORKED EXAMPLE:** clamp_replicas helper.
//! **HARD MODE:** Wipe; rebuild clamp + validate bounds.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClampError {
    MinZero,
    MaxBelowMin,
}

pub fn validate_bounds(min: u32, max: u32) -> Result<(), ClampError> {
    if min == 0 {
        return Err(ClampError::MinZero);
    }
    if max < min {
        return Err(ClampError::MaxBelowMin);
    }
    Ok(())
}

pub fn clamp_replicas(desired: u32, min: u32, max: u32) -> Result<u32, ClampError> {
    validate_bounds(min, max)?;
    Ok(desired.clamp(min, max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_high_and_low() {
        assert_eq!(clamp_replicas(10, 2, 5).unwrap(), 5);
        assert_eq!(clamp_replicas(1, 2, 5).unwrap(), 2);
        assert_eq!(clamp_replicas(3, 2, 5).unwrap(), 3);
    }

    #[test]
    fn rejects_bad_bounds() {
        assert_eq!(clamp_replicas(1, 0, 5), Err(ClampError::MinZero));
        assert_eq!(clamp_replicas(1, 5, 2), Err(ClampError::MaxBelowMin));
    }
}
