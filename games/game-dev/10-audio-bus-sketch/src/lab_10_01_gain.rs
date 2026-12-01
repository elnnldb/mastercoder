//! Lab 10-01 — Bus gain
//!
//! **WHY:** Audio buses scale voice amplitude as data.
//! **WORKED EXAMPLE:** Linear gain clamp + apply.
//! **HARD MODE:** Wipe; rebuild gain apply.

#[derive(Debug, Clone, Copy)]
pub struct Bus {
    pub gain: f32, // 0..1 linear
}

pub fn clamp_gain(g: f32) -> f32 {
    g.clamp(0.0, 1.0)
}

pub fn apply_gain(sample: f32, bus: Bus) -> f32 {
    sample * clamp_gain(bus.gain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_and_clamps() {
        let b = Bus { gain: 0.5 };
        assert!((apply_gain(2.0, b) - 1.0).abs() < 1e-6);
        assert_eq!(clamp_gain(1.5), 1.0);
        assert_eq!(clamp_gain(-0.1), 0.0);
    }
}
