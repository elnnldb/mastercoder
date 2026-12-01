//! Lab 12-02 — Disruption allowed
//!
//! **WHY:** Voluntary eviction allowed only if remaining healthy ≥ minAvailable.
//! **WORKED EXAMPLE:** disruption_allowed(healthy, min_available).
//! **HARD MODE:** Wipe; rebuild gate.

pub fn disruption_allowed(healthy: u32, min_available: u32) -> bool {
    healthy.saturating_sub(1) >= min_available
}

pub fn disruptions_remaining(healthy: u32, min_available: u32) -> u32 {
    healthy.saturating_sub(min_available)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_when_at_floor() {
        assert!(!disruption_allowed(3, 3));
        assert_eq!(disruptions_remaining(3, 3), 0);
    }

    #[test]
    fn allows_when_above_floor() {
        assert!(disruption_allowed(5, 3));
        assert_eq!(disruptions_remaining(5, 3), 2);
        // after one disruption still ok: 4 >= 3
        assert!(disruption_allowed(4, 3));
    }
}
