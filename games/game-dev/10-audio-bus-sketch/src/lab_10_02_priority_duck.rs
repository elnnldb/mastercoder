//! Lab 10-02 — Priority ducking
//!
//! **WHY:** High-priority cues duck lower buses.
//! **WORKED EXAMPLE:** Effective gain from priority + duck factor.
//! **HARD MODE:** Wipe; rebuild ducking.

use crate::lab_10_01_gain::{apply_gain, Bus};

#[derive(Debug, Clone, Copy)]
pub struct Voice {
    pub priority: u8, // higher wins
    pub bus_gain: f32,
    pub sample: f32,
}

/// If any voice has higher priority, duck this voice by `duck`.
pub fn ducked_sample(v: &Voice, others: &[Voice], duck: f32) -> f32 {
    let ducked = others.iter().any(|o| o.priority > v.priority);
    let gain = if ducked {
        v.bus_gain * (1.0 - duck.clamp(0.0, 1.0))
    } else {
        v.bus_gain
    };
    apply_gain(v.sample, Bus { gain })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ducks_lower_priority() {
        let music = Voice {
            priority: 1,
            bus_gain: 1.0,
            sample: 1.0,
        };
        let vo = Voice {
            priority: 10,
            bus_gain: 1.0,
            sample: 1.0,
        };
        let out = ducked_sample(&music, &[vo], 0.7);
        assert!((out - 0.3).abs() < 1e-6);
        let unducked = ducked_sample(&vo, &[music], 0.7);
        assert!((unducked - 1.0).abs() < 1e-6);
    }
}
