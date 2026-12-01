//! Lab 13-01 — XP delivery gate
//!
//! **WHY:** XP ship requires CI, TDD, and sustainable pace.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, Default)]
pub struct XpShipFlags {
    pub tdd: bool,
    pub ci_green: bool,
    pub yagni: bool,
    pub refactor_safe: bool,
    pub pace: bool,
}

pub fn xp_gate(f: XpShipFlags) -> bool {
    f.tdd && f.ci_green && f.yagni && f.refactor_safe && f.pace
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all() {
        let f = XpShipFlags { tdd: true, ci_green: true, yagni: true, refactor_safe: true, pace: true };
        assert!(xp_gate(f));
    }
}
