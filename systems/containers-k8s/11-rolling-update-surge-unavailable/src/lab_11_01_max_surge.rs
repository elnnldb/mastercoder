//! Lab 11-01 — Max surge
//!
//! **WHY:** During rollout, extra pods above desired are capped by maxSurge.
//! **WORKED EXAMPLE:** Compute max allowed total pods and surge room.
//! **HARD MODE:** Wipe; rebuild surge helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurgeError;

pub fn max_total_pods(desired: u32, max_surge: u32) -> Result<u32, SurgeError> {
    if desired == 0 {
        return Err(SurgeError);
    }
    Ok(desired.saturating_add(max_surge))
}

pub fn surge_room(desired: u32, max_surge: u32, current_total: u32) -> Result<u32, SurgeError> {
    let max = max_total_pods(desired, max_surge)?;
    Ok(max.saturating_sub(current_total))
}

pub fn can_create_new(desired: u32, max_surge: u32, current_total: u32) -> Result<bool, SurgeError> {
    Ok(surge_room(desired, max_surge, current_total)? > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surge_caps_total() {
        assert_eq!(max_total_pods(10, 2).unwrap(), 12);
        assert_eq!(surge_room(10, 2, 11).unwrap(), 1);
        assert!(can_create_new(10, 2, 11).unwrap());
        assert!(!can_create_new(10, 2, 12).unwrap());
    }

    #[test]
    fn rejects_zero_desired() {
        assert!(max_total_pods(0, 1).is_err());
    }
}
