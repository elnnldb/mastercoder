//! Lab 09-02 — Background steps ship flags
//!
//! **WHY:** Background prepended to each scenario.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, Default)]
pub struct BackgroundStepsFlags {
    pub ingress: bool,
    pub egress: bool,
    pub audit: bool,
    pub cap_ok: bool,
}

pub fn ship_ready(f: BackgroundStepsFlags) -> bool {
    f.ingress && f.egress && f.audit && f.cap_ok
}

pub fn missing_count(f: BackgroundStepsFlags) -> u8 {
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
        let f = BackgroundStepsFlags {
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
        let f = BackgroundStepsFlags {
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
        let f = BackgroundStepsFlags::default();
        assert!(!ship_ready(f));
        assert_eq!(missing_count(f), 4);
    }
}
