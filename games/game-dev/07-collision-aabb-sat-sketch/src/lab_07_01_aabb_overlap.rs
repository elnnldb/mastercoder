//! Lab 07-01 — AABB overlap
//!
//! **WHY:** Axis-aligned boxes are the first broadphase test.
//! **WORKED EXAMPLE:** Separating-axis on X/Y extents.
//! **HARD MODE:** Wipe; rebuild overlap + intersection.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl Aabb {
    pub fn from_center_size(cx: f32, cy: f32, w: f32, h: f32) -> Self {
        let hx = w * 0.5;
        let hy = h * 0.5;
        Self {
            min_x: cx - hx,
            min_y: cy - hy,
            max_x: cx + hx,
            max_y: cy + hy,
        }
    }

    pub fn overlaps(self, o: Self) -> bool {
        self.min_x <= o.max_x
            && self.max_x >= o.min_x
            && self.min_y <= o.max_y
            && self.max_y >= o.min_y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlaps_and_separates() {
        let a = Aabb::from_center_size(0.0, 0.0, 2.0, 2.0);
        let b = Aabb::from_center_size(1.0, 0.0, 2.0, 2.0);
        let c = Aabb::from_center_size(5.0, 0.0, 2.0, 2.0);
        assert!(a.overlaps(b));
        assert!(!a.overlaps(c));
    }
}
