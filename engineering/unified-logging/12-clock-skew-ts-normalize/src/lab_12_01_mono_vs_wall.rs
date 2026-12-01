//! Lab 12-01 — Mono vs wall
//!
//! **WHY:** Monotonic clocks are for duration; wall for log ts.
//! **WORKED EXAMPLE:** Classify clock kinds.
//! **HARD MODE:** Wipe; rebuild classify/use_for_log_ts.
//! **FIDELITY:** Clock-kind teaching sketch.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockKind {
    Wall,
    Monotonic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    LogTimestamp,
    DurationOnly,
}

pub fn use_for(kind: ClockKind) -> Use {
    match kind {
        ClockKind::Wall => Use::LogTimestamp,
        ClockKind::Monotonic => Use::DurationOnly,
    }
}

pub fn ok_for_log_ts(kind: ClockKind) -> bool {
    use_for(kind) == Use::LogTimestamp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_for_logs_mono_for_duration() {
        assert!(ok_for_log_ts(ClockKind::Wall));
        assert!(!ok_for_log_ts(ClockKind::Monotonic));
        assert_eq!(use_for(ClockKind::Monotonic), Use::DurationOnly);
    }
}
