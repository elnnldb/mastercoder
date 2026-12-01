//! Lab 13-02 — XP ready count
//!
//! **WHY:** Partial XP readiness score.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn ready_count(f: crate::lab_13_01_delivery_xp_gate::XpShipFlags) -> u8 {
    [f.tdd, f.ci_green, f.yagni, f.refactor_safe, f.pace]
        .into_iter()
        .filter(|b| *b)
        .count() as u8
}

#[cfg(test)]
mod tests {
    use crate::lab_13_01_delivery_xp_gate::XpShipFlags;
    use super::*;

    #[test]
    fn partial() {
        let f = XpShipFlags { tdd: true, ci_green: false, yagni: true, refactor_safe: true, pace: false };
        assert_eq!(ready_count(f), 3);
    }
}
