//! Lab 03-02 — Child deadline propagation
//!
//! **WHY:** Child RPCs that ignore parent deadlines cause tail latency explosions.
//! **HARD MODE:** Wipe; rebuild child_deadline.

pub fn child_deadline(parent_dl: u64, now_ms: u64, local_cap_ms: u64) -> Option<u64> {
    if parent_dl <= now_ms || local_cap_ms == 0 {
        return None;
    }
    let local = now_ms.saturating_add(local_cap_ms);
    Some(parent_dl.min(local))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_parent() {
        assert_eq!(child_deadline(2000, 1000, 5000), Some(2000));
    }

    #[test]
    fn respects_local_cap() {
        assert_eq!(child_deadline(9000, 1000, 200), Some(1200));
    }

    #[test]
    fn fail_closed_when_parent_expired() {
        assert!(child_deadline(1000, 1000, 50).is_none());
        assert!(child_deadline(2000, 1000, 0).is_none());
    }
}
