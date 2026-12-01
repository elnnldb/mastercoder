//! Lab 15-01 — mos inputs
//!
//! **WHY:** Call quality metrics start from loss/jitter/RTT inputs.
//! **WORKED EXAMPLE:** Bundle QoS inputs.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QosInputs {
    pub loss_ratio: f64,
    pub jitter_ms: f64,
    pub rtt_ms: f64,
}

pub fn valid_inputs(q: QosInputs) -> bool {
    q.loss_ratio >= 0.0
        && q.loss_ratio <= 1.0
        && q.jitter_ms >= 0.0
        && q.rtt_ms >= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates() {
        assert!(valid_inputs(QosInputs {
            loss_ratio: 0.01,
            jitter_ms: 20.0,
            rtt_ms: 80.0,
        }));
        assert!(!valid_inputs(QosInputs {
            loss_ratio: 1.5,
            jitter_ms: 0.0,
            rtt_ms: 0.0,
        }));
    }
}

