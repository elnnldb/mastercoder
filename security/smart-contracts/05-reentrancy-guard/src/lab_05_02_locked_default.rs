//! Lab 05-02 — Default NonEntered + nested call simulation
//!
//! **WHY:** Guards must start unlocked (`NonEntered`). Nested protected calls
//! through a callback façade must hard-fail, not silently proceed.
//! **WORKED EXAMPLE:** outer with_guard attempts nested enter → ReentrantCall.
//! **HARD MODE:** Wipe; rebuild nested simulation + default_unlocked check.

use crate::lab_05_01_guard::{Guard, GuardErr, GuardStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NestedErr {
    Guard(GuardErr),
    CallbackFailed(&'static str),
}

/// Simulate an external callback that tries to re-enter the same guard.
pub fn nested_call_rejected(g: &mut Guard) -> Result<(), NestedErr> {
    g.enter().map_err(NestedErr::Guard)?;
    // callback attempts re-entry
    let nested = g.enter();
    let _ = g.exit();
    match nested {
        Err(GuardErr::ReentrantCall) => Ok(()),
        Ok(()) => Err(NestedErr::CallbackFailed("nested enter unexpectedly ok")),
        Err(e) => Err(NestedErr::Guard(e)),
    }
}

/// Depth-limited protected section counter (façade for non-reentrant depth=1).
pub fn protected_depth(g: &Guard) -> u32 {
    match g.status() {
        GuardStatus::NonEntered => 0,
        GuardStatus::Entered => 1,
    }
}

pub fn default_unlocked() -> bool {
    Guard::new().status() == GuardStatus::NonEntered
}

/// Try enter returning bool (compat with older façade tests).
pub fn try_enter(g: &mut Guard) -> bool {
    g.enter().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_unlocked_and_nested_rejected() {
        assert!(default_unlocked());
        let mut g = Guard::new();
        assert_eq!(protected_depth(&g), 0);
        assert!(nested_call_rejected(&mut g).is_ok());
        assert_eq!(g.status(), GuardStatus::NonEntered);
    }

    #[test]
    fn try_enter_blocks_second() {
        let mut g = Guard::new();
        assert!(try_enter(&mut g));
        assert!(!try_enter(&mut g));
        assert_eq!(protected_depth(&g), 1);
        g.exit().unwrap();
        assert!(try_enter(&mut g));
    }
}
