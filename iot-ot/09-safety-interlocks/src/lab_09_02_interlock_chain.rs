//! Lab 09-02 — Interlock chain
//!
//! **WHY:** Interlocks are AND chains — any open link drops the permit.
//! **WORKED EXAMPLE:** guards [True,True,False] → permit False.
//! **HARD MODE:** Wipe; add bypass with audit; teach why silent bypass is forbidden.

pub fn permit(run_request: bool, guards: &[bool]) -> bool {
    run_request && guards.iter().all(|&g| g)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interlock() {
        assert!(permit(true, &[true, true, true]));
        assert!(!permit(true, &[true, false, true]));
        assert!(!permit(false, &[true, true, true]));
    }
}

