//! Lab 14-02 — Per-reason counter increments
//!
//! **WHY:** Metrics must attribute every drop to a reason.
//! **WORKED EXAMPLE:** `DropCounters` map-like fields.
//! **HARD MODE:** Wipe; rebuild `record_drop`.
//! AUTHORIZED LAB ONLY.

use crate::lab_14_01_drop_reason_enum::DropReason;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DropCounters {
    pub ring_full: u64,
    pub oversize: u64,
    pub truncated: u64,
    pub policy_deny: u64,
    pub auth_missing: u64,
}

impl DropCounters {
    pub fn record(&mut self, reason: DropReason) {
        match reason {
            DropReason::RingFull => self.ring_full += 1,
            DropReason::Oversize => self.oversize += 1,
            DropReason::Truncated => self.truncated += 1,
            DropReason::PolicyDeny => self.policy_deny += 1,
            DropReason::AuthMissing => self.auth_missing += 1,
        }
    }

    pub fn total(&self) -> u64 {
        self.ring_full + self.oversize + self.truncated + self.policy_deny + self.auth_missing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increments_per_reason() {
        let mut c = DropCounters::default();
        c.record(DropReason::RingFull);
        c.record(DropReason::RingFull);
        c.record(DropReason::Oversize);
        assert_eq!(c.ring_full, 2);
        assert_eq!(c.oversize, 1);
        assert_eq!(c.total(), 3);
    }
}
