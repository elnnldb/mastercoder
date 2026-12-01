//! Lab 10-02 — Greedy NMS by score
//!
//! **WHY:** Detectors emit overlapping boxes; greedy NMS keeps highest score then
//! suppresses neighbors above an IoU threshold.
//! **WORKED EXAMPLE:** Two overlapping boxes scores 0.9/0.5 thr=0.5 → keep only first.
//! **HARD MODE:** Wipe; rebuild greedy_nms.

use crate::lab_10_01_iou::{BBox, BBoxErr};

#[derive(Debug, Clone, PartialEq)]
pub struct Detection {
    pub bbox: BBox,
    pub score: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NmsErr {
    Empty,
    BadThreshold,
    BadScore,
    BBox(BBoxErr),
}

pub fn suppress(iou_v: f64, thr: f64, score: f64, best: f64) -> bool {
    iou_v >= thr && score < best
}

pub fn greedy_nms(dets: &[Detection], iou_thr: f64) -> Result<Vec<Detection>, NmsErr> {
    if !(0.0..=1.0).contains(&iou_thr) || !iou_thr.is_finite() {
        return Err(NmsErr::BadThreshold);
    }
    if dets.is_empty() {
        return Err(NmsErr::Empty);
    }
    if dets.iter().any(|d| !d.score.is_finite()) {
        return Err(NmsErr::BadScore);
    }
    let mut order: Vec<usize> = (0..dets.len()).collect();
    order.sort_by(|&i, &j| {
        dets[j]
            .score
            .partial_cmp(&dets[i].score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut kept: Vec<Detection> = Vec::new();
    let mut suppressed = vec![false; dets.len()];
    for i in order {
        if suppressed[i] {
            continue;
        }
        let cur = dets[i].clone();
        kept.push(cur.clone());
        for j in 0..dets.len() {
            if suppressed[j] || j == i {
                continue;
            }
            let ov = cur.bbox.iou_with(&dets[j].bbox);
            if ov >= iou_thr {
                suppressed[j] = true;
            }
        }
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn det(box_: [f64; 4], score: f64) -> Detection {
        Detection {
            bbox: BBox::from_array(box_).unwrap(),
            score,
        }
    }

    #[test]
    fn greedy_keeps_highest() {
        let dets = [
            det([0.0, 0.0, 2.0, 2.0], 0.9),
            det([0.5, 0.5, 2.5, 2.5], 0.5),
            det([10.0, 10.0, 12.0, 12.0], 0.8),
        ];
        let kept = greedy_nms(&dets, 0.3).unwrap();
        assert_eq!(kept.len(), 2);
        assert!((kept[0].score - 0.9).abs() < 1e-12);
        assert!((kept[1].score - 0.8).abs() < 1e-12);
        assert!(suppress(0.7, 0.5, 0.2, 0.9));
    }

    #[test]
    fn empty_and_bad_thr() {
        assert_eq!(greedy_nms(&[], 0.5), Err(NmsErr::Empty));
        let dets = [det([0.0, 0.0, 1.0, 1.0], 0.5)];
        assert_eq!(greedy_nms(&dets, 1.5), Err(NmsErr::BadThreshold));
        assert_eq!(
            greedy_nms(&[Detection {
                bbox: BBox::try_new(0.0, 0.0, 1.0, 1.0).unwrap(),
                score: f64::NAN
            }], 0.5),
            Err(NmsErr::BadScore)
        );
    }

    #[test]
    fn high_threshold_keeps_overlap() {
        let dets = [
            det([0.0, 0.0, 2.0, 2.0], 0.9),
            det([1.0, 1.0, 3.0, 3.0], 0.8),
        ];
        // IoU = 1/7 ≈ 0.142; thr=0.5 → both kept
        let kept = greedy_nms(&dets, 0.5).unwrap();
        assert_eq!(kept.len(), 2);
    }
}
