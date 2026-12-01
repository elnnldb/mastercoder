//! Lab 10-02 — Cross-zone policy
//!
//! **WHY:** Only adjacent (or mediated) zone hops should be allowed.
//! **WORKED EXAMPLE:** plc→hmi ok; plc→cloud denied without broker.
//! **HARD MODE:** Wipe; require broker asset; teach unidirectional gateways.

use crate::lab_10_01_zone_model::level_of;

pub fn allowed(src: &str, dst: &str, via_broker: bool) -> bool {
    let a = level_of(src);
    let b = level_of(dst);
    if (a - b).abs() <= 1.0 {
        return true;
    }
    via_broker && a.min(b) <= 3.5 && 3.5 <= a.max(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy() {
        assert!(allowed("plc", "hmi", false));
        assert!(!allowed("plc", "cloud", false));
        assert!(allowed("plc", "cloud", true));
    }
}

