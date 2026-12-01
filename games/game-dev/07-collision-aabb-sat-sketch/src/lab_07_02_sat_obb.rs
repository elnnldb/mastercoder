//! Lab 07-02 — SAT for OBB sketch
//!
//! **WHY:** Oriented boxes need projected-axis separation tests.
//! **WORKED EXAMPLE:** 2D OBB vs OBB via SAT on 4 axes.
//! **HARD MODE:** Wipe; rebuild projections.

#[derive(Debug, Clone, Copy)]
pub struct Obb2 {
    pub cx: f32,
    pub cy: f32,
    pub hx: f32, // half extents
    pub hy: f32,
    pub angle: f32,
}

fn axes(o: Obb2) -> [(f32, f32); 2] {
    let (c, s) = (o.angle.cos(), o.angle.sin());
    [(c, s), (-s, c)]
}

fn corners(o: Obb2) -> [(f32, f32); 4] {
    let (c, s) = (o.angle.cos(), o.angle.sin());
    let local = [(-o.hx, -o.hy), (o.hx, -o.hy), (o.hx, o.hy), (-o.hx, o.hy)];
    let mut out = [(0.0, 0.0); 4];
    for (i, (x, y)) in local.into_iter().enumerate() {
        out[i] = (o.cx + c * x - s * y, o.cy + s * x + c * y);
    }
    out
}

fn project(pts: &[(f32, f32)], axis: (f32, f32)) -> (f32, f32) {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for &(x, y) in pts {
        let d = x * axis.0 + y * axis.1;
        min = min.min(d);
        max = max.max(d);
    }
    (min, max)
}

pub fn sat_overlap(a: Obb2, b: Obb2) -> bool {
    let ca = corners(a);
    let cb = corners(b);
    let mut all_axes = Vec::with_capacity(4);
    all_axes.extend_from_slice(&axes(a));
    all_axes.extend_from_slice(&axes(b));
    for ax in all_axes {
        let (amin, amax) = project(&ca, ax);
        let (bmin, bmax) = project(&cb, ax);
        if amax < bmin || bmax < amin {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_4;

    #[test]
    fn aabb_like_overlap() {
        let a = Obb2 {
            cx: 0.0,
            cy: 0.0,
            hx: 1.0,
            hy: 1.0,
            angle: 0.0,
        };
        let b = Obb2 {
            cx: 1.5,
            cy: 0.0,
            hx: 1.0,
            hy: 1.0,
            angle: 0.0,
        };
        assert!(sat_overlap(a, b));
        let c = Obb2 {
            cx: 3.0,
            cy: 0.0,
            hx: 1.0,
            hy: 1.0,
            angle: 0.0,
        };
        assert!(!sat_overlap(a, c));
    }

    #[test]
    fn rotated_can_separate() {
        let a = Obb2 {
            cx: 0.0,
            cy: 0.0,
            hx: 1.0,
            hy: 0.2,
            angle: 0.0,
        };
        let b = Obb2 {
            cx: 0.0,
            cy: 1.5,
            hx: 1.0,
            hy: 0.2,
            angle: FRAC_PI_4,
        };
        assert!(!sat_overlap(a, b));
    }
}
