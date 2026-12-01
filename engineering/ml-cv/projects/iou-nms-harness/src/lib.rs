//! Adversarial IoU + greedy NMS harness.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box2 {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub score: f32,
}

pub fn iou(a: Box2, b: Box2) -> f32 {
    let ix1 = a.x1.max(b.x1);
    let iy1 = a.y1.max(b.y1);
    let ix2 = a.x2.min(b.x2);
    let iy2 = a.y2.min(b.y2);
    let iw = (ix2 - ix1).max(0.0);
    let ih = (iy2 - iy1).max(0.0);
    let inter = iw * ih;
    let aa = (a.x2 - a.x1).max(0.0) * (a.y2 - a.y1).max(0.0);
    let ab = (b.x2 - b.x1).max(0.0) * (b.y2 - b.y1).max(0.0);
    let uni = aa + ab - inter;
    if uni <= 0.0 {
        0.0
    } else {
        inter / uni
    }
}

pub fn nms(mut boxes: Vec<Box2>, thr: f32) -> Result<Vec<Box2>, &'static str> {
    if !(0.0..=1.0).contains(&thr) {
        return Err("bad-thr");
    }
    boxes.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    let mut keep = Vec::new();
    while let Some(best) = boxes.first().copied() {
        keep.push(best);
        boxes = boxes
            .into_iter()
            .skip(1)
            .filter(|b| iou(best, *b) <= thr)
            .collect();
    }
    Ok(keep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iou_and_nms() {
        let a = Box2 { x1: 0.0, y1: 0.0, x2: 2.0, y2: 2.0, score: 0.9 };
        let b = Box2 { x1: 1.0, y1: 1.0, x2: 3.0, y2: 3.0, score: 0.8 };
        assert!(iou(a, b) > 0.0);
        let kept = nms(vec![a, b], 0.1).unwrap();
        assert_eq!(kept.len(), 1);
    }

    #[test]
    fn bad_thr() {
        assert_eq!(nms(vec![], 1.5), Err("bad-thr"));
    }
}
