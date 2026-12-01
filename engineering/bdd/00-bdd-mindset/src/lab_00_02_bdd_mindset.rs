//! Lab 00-02 — BDD mindset ship flags
//!
//! **WHY:** Given/When/Then expresses behavior, not implementation.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, Default)]
pub struct BddMindsetFlags {
    pub ingress: bool,
    pub egress: bool,
    pub audit: bool,
    pub cap_ok: bool,
}

pub fn ship_ready(f: BddMindsetFlags) -> bool {
    f.ingress && f.egress && f.audit && f.cap_ok
}

pub fn missing_count(f: BddMindsetFlags) -> u8 {
    [f.ingress, f.egress, f.audit, f.cap_ok]
        .into_iter()
        .filter(|b| !b)
        .count() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_green() {
        let f = BddMindsetFlags {
            ingress: true,
            egress: true,
            audit: true,
            cap_ok: true,
        };
        assert!(ship_ready(f));
        assert_eq!(missing_count(f), 0);
    }

    #[test]
    fn one_missing() {
        let f = BddMindsetFlags {
            ingress: true,
            egress: false,
            audit: true,
            cap_ok: true,
        };
        assert!(!ship_ready(f));
        assert_eq!(missing_count(f), 1);
    }

    #[test]
    fn default_fail_closed() {
        let f = BddMindsetFlags::default();
        assert!(!ship_ready(f));
        assert_eq!(missing_count(f), 4);
    }
}
