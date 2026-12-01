pub fn suppress(iou_v:f64, thr:f64, score:f64, best:f64) -> bool { iou_v>=thr && score<best }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(suppress(0.7,0.5,0.2,0.9));} }
