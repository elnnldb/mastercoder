//! Lab 16-02 — Conformance checklist gate
//!
//! **WHY:** Ship only when lossless + explicit-drop invariants hold.
//! **WORKED EXAMPLE:** Checklist must all pass (fail-closed).
//! **HARD MODE:** Wipe; rebuild `conformance_pass`.
//! AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConformanceReport {
    pub goldens_ok: bool,
    pub drops_explicit: bool,
    pub reject_not_truncate: bool,
    pub auth_fail_closed: bool,
}

pub fn conformance_pass(r: &ConformanceReport) -> bool {
    r.goldens_ok && r.drops_explicit && r.reject_not_truncate && r.auth_fail_closed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_required() {
        let mut r = ConformanceReport {
            goldens_ok: true,
            drops_explicit: true,
            reject_not_truncate: true,
            auth_fail_closed: true,
        };
        assert!(conformance_pass(&r));
        r.drops_explicit = false;
        assert!(!conformance_pass(&r));
    }
}
