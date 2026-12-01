//! Lab 06-01 — fraction lost
//!
//! **WHY:** RTCP RR reports fraction lost (8-bit fixed point).
//! **WORKED EXAMPLE:** Store/interpret fraction lost.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


/// fraction_lost is 8-bit: lost_fraction = value / 256.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceptionReport {
    pub fraction_lost: u8,
    pub ssrc: u32,
}

pub fn loss_ratio(rr: ReceptionReport) -> f64 {
    rr.fraction_lost as f64 / 256.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratio() {
        let rr = ReceptionReport {
            fraction_lost: 128,
            ssrc: 1,
        };
        assert!((loss_ratio(rr) - 0.5).abs() < 1e-9);
    }
}

