//! Lab 06-02 — Scan cycle execute
//!
//! **WHY:** Scan cycle: read → logic → write. Overrun means logic took longer than period.
//! **WORKED EXAMPLE:** AND of inputs drives output; detect overrun when elapsed > period.
//! **HARD MODE:** Wipe; add watchdog; teach deterministic scan time.
//! Defensive/educational only.

use crate::lab_06_01_io_image::IoImage;

pub fn scan_once(img: &mut IoImage, physical_in: &[bool], period_ms: i32, elapsed_ms: i32) -> bool {
    img.sample_inputs(physical_in);
    img.outputs[0] = img.inputs[0] && img.inputs[1];
    let _ = img.write_outputs();
    elapsed_ms > period_ms
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan() {
        let mut img = IoImage::new(2, 1);
        assert!(!scan_once(&mut img, &[true, true], 10, 5));
        assert!(img.outputs[0]);
        assert!(scan_once(&mut img, &[true, false], 10, 12));
    }
}

