//! Lab 11-02 — Max unavailable
//!
//! **WHY:** Available pods must stay ≥ desired − maxUnavailable.
//! **WORKED EXAMPLE:** Gate whether a pod may be terminated.
//! **HARD MODE:** Wipe; rebuild unavailable gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnavailError;

pub fn min_available(desired: u32, max_unavailable: u32) -> Result<u32, UnavailError> {
    if desired == 0 {
        return Err(UnavailError);
    }
    Ok(desired.saturating_sub(max_unavailable).max(0))
}

pub fn can_terminate(
    desired: u32,
    max_unavailable: u32,
    currently_available: u32,
) -> Result<bool, UnavailError> {
    let min = min_available(desired, max_unavailable)?;
    Ok(currently_available > min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_floor() {
        // desired 10, maxUnavailable 2 ⇒ min available 8
        assert_eq!(min_available(10, 2).unwrap(), 8);
        assert!(can_terminate(10, 2, 9).unwrap());
        assert!(!can_terminate(10, 2, 8).unwrap());
    }

    #[test]
    fn unavailable_ge_desired_means_zero_floor() {
        assert_eq!(min_available(3, 5).unwrap(), 0);
        assert!(can_terminate(3, 5, 1).unwrap());
    }
}
