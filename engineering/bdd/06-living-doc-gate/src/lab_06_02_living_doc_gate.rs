//! Lab 06-02 — Living doc gate ship flags
//!
//! **WHY:** Executable specs must stay green for docs publish.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, Default)]
pub struct LivingDocGateFlags {
    pub ingress: bool,
    pub egress: bool,
    pub audit: bool,
    pub cap_ok: bool,
}

pub fn ship_ready(f: LivingDocGateFlags) -> bool {
    f.ingress && f.egress && f.audit && f.cap_ok
}

pub fn missing_count(f: LivingDocGateFlags) -> u8 {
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
        let f = LivingDocGateFlags {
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
        let f = LivingDocGateFlags {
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
        let f = LivingDocGateFlags::default();
        assert!(!ship_ready(f));
        assert_eq!(missing_count(f), 4);
    }
}
