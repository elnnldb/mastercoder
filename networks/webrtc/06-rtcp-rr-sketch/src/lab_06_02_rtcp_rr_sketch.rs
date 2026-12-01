//! Lab 06-02 — rtcp rr sketch
//!
//! **WHY:** Parse a minimal RR sketch from fields.
//! **WORKED EXAMPLE:** Validate RR has SSRC + fraction.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_06_01_fraction_lost::ReceptionReport;

pub fn make_rr(ssrc: u32, fraction_lost: u8) -> ReceptionReport {
    ReceptionReport {
        fraction_lost,
        ssrc,
    }
}

pub fn is_high_loss(rr: ReceptionReport, threshold: u8) -> bool {
    rr.fraction_lost >= threshold
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_loss() {
        let rr = make_rr(9, 200);
        assert!(is_high_loss(rr, 128));
        assert!(!is_high_loss(make_rr(9, 10), 128));
    }
}

