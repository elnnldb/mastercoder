//! Lab 08-02 — Gravity integration
//!
//! **WHY:** Apply constant gravity through Verlet steps.
//! **WORKED EXAMPLE:** Fall under g; check displacement ~ 0.5 g t^2.
//! **HARD MODE:** Wipe; rebuild gravity loop.

use crate::lab_08_01_verlet_step::{verlet_step, Particle};

pub fn simulate_fall(steps: u32, dt: f32, g: f32) -> Particle {
    let mut p = Particle {
        x: 0.0,
        y: 0.0,
        prev_x: 0.0,
        prev_y: 0.0,
    };
    for _ in 0..steps {
        verlet_step(&mut p, 0.0, -g, dt);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_approximately_half_gt2() {
        let dt = 0.01;
        let steps = 100; // t = 1s
        let g = 9.81;
        let p = simulate_fall(steps, dt, g);
        let t = steps as f32 * dt;
        let expected = -0.5 * g * t * t;
        // Verlet with zero initial velocity needs a first-step nuance;
        // after many steps it tracks closely.
        assert!((p.y - expected).abs() < 0.15, "y={} expected~{}", p.y, expected);
        assert!(p.y < 0.0);
    }
}
