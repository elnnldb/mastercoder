//! Lab 15-02 — mos score sketch
//!
//! **WHY:** MOS-like score sketch from QoS inputs (not ITU E-model certified).
//! **WORKED EXAMPLE:** Map loss/jitter/rtt → 1.0..5.0 sketch.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_15_01_mos_inputs::QosInputs;

/// Teaching sketch only — not a standards-grade MOS calculator.
pub fn mos_like(q: QosInputs) -> f64 {
    let mut score = 5.0;
    score -= q.loss_ratio * 4.0;
    score -= (q.jitter_ms / 100.0).min(1.5);
    score -= (q.rtt_ms / 300.0).min(1.0);
    score.clamp(1.0, 5.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_call_high() {
        let s = mos_like(QosInputs {
            loss_ratio: 0.0,
            jitter_ms: 5.0,
            rtt_ms: 40.0,
        });
        assert!(s > 4.0);
    }

    #[test]
    fn bad_call_low() {
        let s = mos_like(QosInputs {
            loss_ratio: 0.3,
            jitter_ms: 80.0,
            rtt_ms: 400.0,
        });
        assert!(s < 3.0);
    }
}

