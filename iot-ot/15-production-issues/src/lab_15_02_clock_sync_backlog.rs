//! Lab 15-02 — Clock skew + backlog
//!
//! **WHY:** Unsynced clocks disorder events; backlogs amplify staleness.
//! **WORKED EXAMPLE:** detect skew > threshold; backlog depth from queued count.
//! **HARD MODE:** Wipe; use monotonic for intervals; teach NTP/PTP roles.

pub fn skew_too_high(device_ts: i64, gateway_ts: i64, max_skew_s: i64) -> bool {
    (device_ts - gateway_ts).abs() > max_skew_s
}

pub fn backlog_depth(queued: i32, capacity: i32) -> f64 {
    assert!(capacity > 0, "capacity");
    f64::from(queued) / f64::from(capacity)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skew_backlog() {
        assert!(skew_too_high(100, 130, 20));
        assert!(!skew_too_high(100, 110, 20));
        assert_eq!(backlog_depth(50, 100), 0.5);
    }
}

