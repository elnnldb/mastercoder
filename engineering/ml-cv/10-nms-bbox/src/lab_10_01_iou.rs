//! Lab 10-01 — Axis-aligned IoU
//!
//! **WHY:** NMS depends on correct intersection-over-union; degenerate boxes → 0.
//! **WORKED EXAMPLE:** [0,0,2,2] vs [1,1,3,3] → inter=1, union=7, IoU=1/7.
//! **HARD MODE:** Wipe; rebuild BBox + iou with validation.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BBox {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BBoxErr {
    Degenerate,
    NonFinite,
}

impl BBox {
    pub fn try_new(x1: f64, y1: f64, x2: f64, y2: f64) -> Result<Self, BBoxErr> {
        if ![x1, y1, x2, y2].iter().all(|v| v.is_finite()) {
            return Err(BBoxErr::NonFinite);
        }
        if x2 <= x1 || y2 <= y1 {
            return Err(BBoxErr::Degenerate);
        }
        Ok(Self { x1, y1, x2, y2 })
    }

    pub fn from_array(a: [f64; 4]) -> Result<Self, BBoxErr> {
        Self::try_new(a[0], a[1], a[2], a[3])
    }

    pub fn area(&self) -> f64 {
        (self.x2 - self.x1) * (self.y2 - self.y1)
    }

    pub fn intersection_area(&self, other: &BBox) -> f64 {
        let x1 = self.x1.max(other.x1);
        let y1 = self.y1.max(other.y1);
        let x2 = self.x2.min(other.x2);
        let y2 = self.y2.min(other.y2);
        (x2 - x1).max(0.0) * (y2 - y1).max(0.0)
    }

    pub fn iou_with(&self, other: &BBox) -> f64 {
        let inter = self.intersection_area(other);
        let uni = self.area() + other.area() - inter;
        if uni <= 0.0 {
            0.0
        } else {
            inter / uni
        }
    }
}

pub fn iou(a: [f64; 4], b: [f64; 4]) -> f64 {
    match (BBox::from_array(a), BBox::from_array(b)) {
        (Ok(aa), Ok(bb)) => aa.iou_with(&bb),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iou_known_value() {
        let v = iou([0.0, 0.0, 2.0, 2.0], [1.0, 1.0, 3.0, 3.0]);
        assert!((v - 1.0 / 7.0).abs() < 1e-12);
        let a = BBox::try_new(0.0, 0.0, 2.0, 2.0).unwrap();
        let b = BBox::try_new(1.0, 1.0, 3.0, 3.0).unwrap();
        assert!((a.iou_with(&b) - 1.0 / 7.0).abs() < 1e-12);
    }

    #[test]
    fn no_overlap_and_degenerate() {
        assert_eq!(iou([0.0, 0.0, 1.0, 1.0], [2.0, 2.0, 3.0, 3.0]), 0.0);
        assert_eq!(BBox::try_new(1.0, 1.0, 1.0, 2.0), Err(BBoxErr::Degenerate));
        assert_eq!(iou([0.0, 0.0, 1.0, 1.0], [0.0, 0.0, -1.0, 1.0]), 0.0);
        assert_eq!(
            BBox::try_new(0.0, 0.0, 1.0, f64::NAN),
            Err(BBoxErr::NonFinite)
        );
    }

    #[test]
    fn identical_is_one() {
        let a = [0.0, 0.0, 4.0, 4.0];
        assert!((iou(a, a) - 1.0).abs() < 1e-12);
    }
}
