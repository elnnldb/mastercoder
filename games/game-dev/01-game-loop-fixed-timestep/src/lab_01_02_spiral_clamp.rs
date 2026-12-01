//! Lab 01-02 — Spiral-of-death clamp
//!
//! **WHY:** Huge frame spikes can lock the sim in catch-up forever.
//! **WORKED EXAMPLE:** Clamp accumulated time / steps.
//! **HARD MODE:** Wipe; rebuild clamp policy.

#[derive(Debug, Clone)]
pub struct SpiralClamp {
    pub dt: f64,
    pub accumulator: f64,
    pub max_frame_delta: f64,
    pub max_steps: u32,
}

impl SpiralClamp {
    pub fn new(dt: f64, max_frame_delta: f64, max_steps: u32) -> Self {
        Self {
            dt,
            accumulator: 0.0,
            max_frame_delta,
            max_steps,
        }
    }

    pub fn tick(&mut self, mut frame_delta: f64) -> (u32, bool) {
        let clamped = frame_delta > self.max_frame_delta;
        if clamped {
            frame_delta = self.max_frame_delta;
        }
        self.accumulator += frame_delta;
        let mut steps = 0u32;
        while self.accumulator >= self.dt && steps < self.max_steps {
            self.accumulator -= self.dt;
            steps += 1;
        }
        if steps == self.max_steps && self.accumulator >= self.dt {
            self.accumulator = self.accumulator.min(self.dt);
        }
        (steps, clamped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_huge_spike() {
        let mut s = SpiralClamp::new(0.016, 0.05, 4);
        let (steps, clamped) = s.tick(1.0);
        assert!(clamped);
        assert!(steps <= 4);
        assert!(s.accumulator <= 0.05 + 1e-9);
    }

    #[test]
    fn normal_frame_unclamped() {
        let mut s = SpiralClamp::new(0.016, 0.05, 8);
        let (steps, clamped) = s.tick(0.016);
        assert!(!clamped);
        assert_eq!(steps, 1);
    }
}
