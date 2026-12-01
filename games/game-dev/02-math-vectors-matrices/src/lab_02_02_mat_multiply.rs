//! Lab 02-02 — Mat3/Mat4 multiply
//!
//! **WHY:** Transforms compose via matrix multiply.
//! **WORKED EXAMPLE:** Identity, multiply, apply to vector.
//! **HARD MODE:** Wipe; rebuild multiply loops.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat3(pub [[f32; 3]; 3]);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [[f32; 4]; 4]);

impl Mat3 {
    pub fn identity() -> Self {
        Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
    }

    pub fn mul(self, o: Self) -> Self {
        let mut out = [[0.0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = self.0[i][0] * o.0[0][j]
                    + self.0[i][1] * o.0[1][j]
                    + self.0[i][2] * o.0[2][j];
            }
        }
        Self(out)
    }

    pub fn mul_vec(self, v: [f32; 3]) -> [f32; 3] {
        [
            self.0[0][0] * v[0] + self.0[0][1] * v[1] + self.0[0][2] * v[2],
            self.0[1][0] * v[0] + self.0[1][1] * v[1] + self.0[1][2] * v[2],
            self.0[2][0] * v[0] + self.0[2][1] * v[1] + self.0[2][2] * v[2],
        ]
    }
}

impl Mat4 {
    pub fn identity() -> Self {
        let mut m = [[0.0f32; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        Self(m)
    }

    pub fn mul(self, o: Self) -> Self {
        let mut out = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                let mut s = 0.0;
                for k in 0..4 {
                    s += self.0[i][k] * o.0[k][j];
                }
                out[i][j] = s;
            }
        }
        Self(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_mul() {
        let a = Mat3([[1.0, 2.0, 3.0], [0.0, 1.0, 4.0], [5.0, 6.0, 0.0]]);
        let i = Mat3::identity();
        assert_eq!(a.mul(i), a);
        assert_eq!(i.mul(a), a);
    }

    #[test]
    fn scale_then_translate_mat4() {
        let mut s = Mat4::identity();
        s.0[0][0] = 2.0;
        s.0[1][1] = 2.0;
        let mut t = Mat4::identity();
        t.0[0][3] = 1.0;
        let m = t.mul(s);
        let p = [1.0, 0.0, 0.0, 1.0];
        let mut out = [0.0f32; 4];
        for i in 0..4 {
            out[i] = m.0[i][0] * p[0] + m.0[i][1] * p[1] + m.0[i][2] * p[2] + m.0[i][3] * p[3];
        }
        assert!((out[0] - 3.0).abs() < 1e-5);
    }
}
