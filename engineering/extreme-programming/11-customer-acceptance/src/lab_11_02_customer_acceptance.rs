//! Lab 11-02 — Customer test acceptance ship flags
//!
//! **WHY:** Parse acceptance criteria bullets.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, Default)]
pub struct CustomerAcceptanceFlags {
    pub ingress: bool,
    pub egress: bool,
    pub audit: bool,
    pub cap_ok: bool,
}

pub fn ship_ready(f: CustomerAcceptanceFlags) -> bool {
    f.ingress && f.egress && f.audit && f.cap_ok
}

pub fn missing_count(f: CustomerAcceptanceFlags) -> u8 {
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
        let f = CustomerAcceptanceFlags {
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
        let f = CustomerAcceptanceFlags {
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
        let f = CustomerAcceptanceFlags::default();
        assert!(!ship_ready(f));
        assert_eq!(missing_count(f), 4);
    }
}
