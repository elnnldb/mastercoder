//! Lab 08-02 — RCS/MM4 interconnect addressing sketch
//!
//! **WHY:** Hops need originator MMSC, recipient MMSC, and route key.
//! **WORKED EXAMPLE:** Build hop record; reject missing MMSC ids.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterconnectHop {
    pub originator_mmsc: String,
    pub recipient_mmsc: String,
    pub route_key: String,
}

pub fn hop_ok(h: &InterconnectHop) -> bool {
    !h.originator_mmsc.is_empty()
        && !h.recipient_mmsc.is_empty()
        && h.originator_mmsc != h.recipient_mmsc
        && !h.route_key.is_empty()
}

pub fn route_label(h: &InterconnectHop) -> String {
    format!("{}->{}#{}", h.originator_mmsc, h.recipient_mmsc, h.route_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_route_label() {
        let h = InterconnectHop {
            originator_mmsc: "mmsc-a".into(),
            recipient_mmsc: "mmsc-b".into(),
            route_key: "rcs".into(),
        };
        assert!(hop_ok(&h));
        assert_eq!(route_label(&h), "mmsc-a->mmsc-b#rcs");
    }

    #[test]
    fn rejects_same_mmsc() {
        let h = InterconnectHop {
            originator_mmsc: "mmsc-a".into(),
            recipient_mmsc: "mmsc-a".into(),
            route_key: "rcs".into(),
        };
        assert!(!hop_ok(&h));
    }
}
