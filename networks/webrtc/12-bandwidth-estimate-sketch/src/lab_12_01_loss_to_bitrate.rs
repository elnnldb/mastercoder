//! Lab 12-01 — loss to bitrate
//!
//! **WHY:** Bandwidth estimate reacts to loss → lower target bitrate.
//! **WORKED EXAMPLE:** Simple GCC-like sketch: high loss cuts bitrate.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


pub fn target_bitrate(current_bps: u32, loss_ratio: f64) -> u32 {
    if loss_ratio >= 0.1 {
        current_bps / 2
    } else if loss_ratio >= 0.02 {
        (current_bps as f64 * 0.85) as u32
    } else {
        current_bps.saturating_add(current_bps / 20)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reacts_to_loss() {
        assert_eq!(target_bitrate(1_000_000, 0.2), 500_000);
        assert!(target_bitrate(1_000_000, 0.0) > 1_000_000);
    }
}

