//! Lab 08-01 — Verlet position step
//!
//! **WHY:** Verlet integrates with positions only (stable for constraints).
//! **WORKED EXAMPLE:** x' = x + (x - x_prev) + a * dt^2.
//! **HARD MODE:** Wipe; rebuild integrator.

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
}

pub fn verlet_step(p: &mut Particle, ax: f32, ay: f32, dt: f32) {
    let nx = p.x + (p.x - p.prev_x) + ax * dt * dt;
    let ny = p.y + (p.y - p.prev_y) + ay * dt * dt;
    p.prev_x = p.x;
    p.prev_y = p.y;
    p.x = nx;
    p.y = ny;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_velocity_no_accel() {
        let mut p = Particle {
            x: 1.0,
            y: 0.0,
            prev_x: 0.0,
            prev_y: 0.0,
        };
        verlet_step(&mut p, 0.0, 0.0, 1.0);
        assert!((p.x - 2.0).abs() < 1e-5);
        assert!((p.y).abs() < 1e-5);
    }
}
