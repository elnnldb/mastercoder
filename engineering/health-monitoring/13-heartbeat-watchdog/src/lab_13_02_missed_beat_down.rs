//! Lab 13-02 — Missed beat → down
//!
//! **WHY:** Silence is a failure mode; TTL expiry means down.
//! **WORKED EXAMPLE:** is_down(now, last, ttl).
//! **HARD MODE:** Wipe; rebuild watchdog check.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeartbeatStatus {
    Up,
    Down,
    Unknown,
}

pub fn heartbeat_status(now_secs: u64, last_beat: Option<u64>, ttl_secs: u64) -> HeartbeatStatus {
    match last_beat {
        None => HeartbeatStatus::Unknown,
        Some(last) => {
            if now_secs.saturating_sub(last) > ttl_secs {
                HeartbeatStatus::Down
            } else {
                HeartbeatStatus::Up
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missed_beat_down() {
        assert_eq!(
            heartbeat_status(200, Some(100), 50),
            HeartbeatStatus::Down
        );
    }

    #[test]
    fn fresh_up() {
        assert_eq!(heartbeat_status(120, Some(100), 50), HeartbeatStatus::Up);
    }

    #[test]
    fn never_seen_unknown() {
        assert_eq!(heartbeat_status(100, None, 50), HeartbeatStatus::Unknown);
    }
}
