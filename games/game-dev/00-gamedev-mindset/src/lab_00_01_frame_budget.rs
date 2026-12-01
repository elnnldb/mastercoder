//! Lab 00-01 — Frame budget (16.67ms @ 60 Hz)
//!
//! **WHY:** Realtime games must finish update+render inside the frame budget or stutter.
//! **WORKED EXAMPLE:** Budget math + over-budget detection.
//! **HARD MODE:** Wipe; rebuild budget helpers from first principles.

/// Target frame time for 60 Hz in milliseconds.
pub const FRAME_BUDGET_MS_60: f64 = 1000.0 / 60.0;

/// Frame budget in milliseconds for a given Hz.
pub fn frame_budget_ms(hz: f64) -> f64 {
    assert!(hz > 0.0);
    1000.0 / hz
}

/// True when `elapsed_ms` exceeds the 60 Hz budget (with tiny epsilon).
pub fn over_budget(elapsed_ms: f64) -> bool {
    elapsed_ms > FRAME_BUDGET_MS_60 + 1e-9
}

/// Remaining budget; never negative.
pub fn remaining_ms(elapsed_ms: f64, budget_ms: f64) -> f64 {
    (budget_ms - elapsed_ms).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_hz_is_approx_16_67() {
        let b = frame_budget_ms(60.0);
        assert!((b - 16.666666).abs() < 1e-3);
        assert!((FRAME_BUDGET_MS_60 - b).abs() < 1e-9);
    }

    #[test]
    fn detects_over_budget() {
        assert!(!over_budget(16.0));
        assert!(over_budget(17.0));
    }

    #[test]
    fn remaining_clamps() {
        assert!((remaining_ms(10.0, 16.67) - 6.67).abs() < 1e-9);
        assert_eq!(remaining_ms(20.0, 16.67), 0.0);
    }
}
