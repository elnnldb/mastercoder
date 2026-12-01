//! Lab 12-02 — Reject future skew
//!
//! **WHY:** Far-future ts break indexes and alerts.
//! **WORKED EXAMPLE:** reject when ts > now + skew.
//! **HARD MODE:** Wipe; rebuild normalize_ts.
//! **FIDELITY:** Skew gate sketch (milliseconds).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TsError {
    FutureBeyondSkew,
}

pub fn normalize_ts(ts_ms: u64, now_ms: u64, max_future_skew_ms: u64) -> Result<u64, TsError> {
    if ts_ms > now_ms.saturating_add(max_future_skew_ms) {
        return Err(TsError::FutureBeyondSkew);
    }
    Ok(ts_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_within_skew() {
        assert_eq!(normalize_ts(1005, 1000, 10), Ok(1005));
        assert_eq!(normalize_ts(1000, 1000, 10), Ok(1000));
    }

    #[test]
    fn rejects_far_future() {
        assert_eq!(normalize_ts(2000, 1000, 10), Err(TsError::FutureBeyondSkew));
    }
}
