//! Lab 12-02 — bitrate clamp
//!
//! **WHY:** BWE output is clamped to min/max.
//! **WORKED EXAMPLE:** Clamp target.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


pub fn clamp_bitrate(bps: u32, min: u32, max: u32) -> u32 {
    bps.clamp(min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps() {
        assert_eq!(clamp_bitrate(50, 100, 1000), 100);
        assert_eq!(clamp_bitrate(5000, 100, 1000), 1000);
        assert_eq!(clamp_bitrate(500, 100, 1000), 500);
    }
}

