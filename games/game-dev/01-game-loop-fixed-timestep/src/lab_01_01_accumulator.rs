//! Lab 01-01 — Fixed-timestep accumulator
//!
//! **WHY:** Decouple simulation dt from render frame time (Fix Your Timestep!).
//! **WORKED EXAMPLE:** Accumulate wall time; emit fixed steps.
//! **HARD MODE:** Wipe; rebuild accumulator.

#[derive(Debug, Clone)]
pub struct FixedTimestep {
    pub dt: f64,
    pub accumulator: f64,
    pub max_steps_per_frame: u32,
}

impl FixedTimestep {
    pub fn new(dt: f64, max_steps_per_frame: u32) -> Self {
        Self {
            dt,
            accumulator: 0.0,
            max_steps_per_frame,
        }
    }

    /// Add frame delta; return how many fixed steps to run this frame.
    pub fn tick(&mut self, frame_delta: f64) -> u32 {
        self.accumulator += frame_delta;
        let mut steps = 0u32;
        while self.accumulator >= self.dt && steps < self.max_steps_per_frame {
            self.accumulator -= self.dt;
            steps += 1;
        }
        steps
    }

    pub fn alpha(&self) -> f64 {
        self.accumulator / self.dt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_steps_when_frame_is_double_dt() {
        let mut ft = FixedTimestep::new(0.016, 8);
        assert_eq!(ft.tick(0.032), 2);
        assert!(ft.accumulator.abs() < 1e-12);
    }

    #[test]
    fn partial_accumulates() {
        let mut ft = FixedTimestep::new(0.016, 8);
        assert_eq!(ft.tick(0.010), 0);
        assert!((ft.accumulator - 0.010).abs() < 1e-12);
        assert_eq!(ft.tick(0.010), 1);
    }

    #[test]
    fn alpha_in_unit_interval() {
        let mut ft = FixedTimestep::new(0.016, 8);
        ft.tick(0.008);
        let a = ft.alpha();
        assert!(a >= 0.0 && a < 1.0);
    }
}
