//! Lab 03-01 — Local to world matrix
//!
//! **WHY:** Objects store local TRS; rendering needs world space.
//! **WORKED EXAMPLE:** Compose translate * rotateZ * scale (2D affine).
//! **HARD MODE:** Wipe; rebuild composition order.

#[derive(Debug, Clone, Copy)]
pub struct Transform2D {
    pub tx: f32,
    pub ty: f32,
    pub rotation_rad: f32,
    pub sx: f32,
    pub sy: f32,
}

/// 3x3 affine row-major.
pub type Mat3 = [[f32; 3]; 3];

pub fn local_matrix(t: &Transform2D) -> Mat3 {
    let (c, s) = (t.rotation_rad.cos(), t.rotation_rad.sin());
    [
        [c * t.sx, -s * t.sy, t.tx],
        [s * t.sx, c * t.sy, t.ty],
        [0.0, 0.0, 1.0],
    ]
}

pub fn mul3(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

pub fn transform_point(m: Mat3, x: f32, y: f32) -> (f32, f32) {
    (m[0][0] * x + m[0][1] * y + m[0][2], m[1][0] * x + m[1][1] * y + m[1][2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn translate_only() {
        let t = Transform2D {
            tx: 10.0,
            ty: 5.0,
            rotation_rad: 0.0,
            sx: 1.0,
            sy: 1.0,
        };
        let m = local_matrix(&t);
        let (x, y) = transform_point(m, 1.0, 2.0);
        assert!((x - 11.0).abs() < 1e-5 && (y - 7.0).abs() < 1e-5);
    }

    #[test]
    fn rotate_90_scale() {
        let t = Transform2D {
            tx: 0.0,
            ty: 0.0,
            rotation_rad: FRAC_PI_2,
            sx: 2.0,
            sy: 2.0,
        };
        let m = local_matrix(&t);
        let (x, y) = transform_point(m, 1.0, 0.0);
        assert!(x.abs() < 1e-4 && (y - 2.0).abs() < 1e-4);
    }
}
