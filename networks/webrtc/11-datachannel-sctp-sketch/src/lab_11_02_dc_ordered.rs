//! Lab 11-02 — dc ordered
//!
//! **WHY:** SCTP data channels may be ordered or unordered.
//! **WORKED EXAMPLE:** Model ordered flag semantics for delivery sketch.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_11_01_dc_label::DataChannel;

pub fn must_preserve_order(dc: &DataChannel) -> bool {
    dc.ordered
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_flag() {
        let o = DataChannel {
            label: "chat".into(),
            ordered: true,
        };
        let u = DataChannel {
            label: "game".into(),
            ordered: false,
        };
        assert!(must_preserve_order(&o));
        assert!(!must_preserve_order(&u));
    }
}

