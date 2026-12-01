//! Lab 02-01 — Handshake state machine
//!
//! **WHY:** Skipping handshake states desyncs capabilities.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HsState {
    Hello,
    WaitAck,
    Ready,
    Failed,
}

pub fn advance(state: HsState, event: &str) -> Option<HsState> {
    match (state, event) {
        (HsState::Hello, "ack") => Some(HsState::WaitAck),
        (HsState::WaitAck, "capabilities") => Some(HsState::Ready),
        (_, "abort") => Some(HsState::Failed),
        _ => None,
    }
}

pub fn ready(state: HsState) -> bool {
    state == HsState::Ready
}


/// Operator hint for fail-closed error codes (façade only).
pub fn hint_for(code: &str) -> &'static str {
    match code {
        "empty" | "zero-cap" | "too-many" | "too-long" | "short" | "truncated" => "check-input-bounds",
        "flood" | "stale" | "banned" | "sybil" | "low-diversity" => "deny-peer",
        "oversize" | "bucket-full" | "full" | "at-cap" => "enforce-cap",
        _ => "unknown-fail-closed",
    }
}

pub fn deny_unknown_hint(code: &str) -> bool {
    hint_for(code) == "unknown-fail-closed"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let s = advance(HsState::Hello, "ack").unwrap();
        let s = advance(s, "capabilities").unwrap();
        assert!(ready(s));
    }

    #[test]
    fn invalid_transition_fail_closed() {
        assert!(advance(HsState::Hello, "capabilities").is_none());
    }

    #[test]
    fn abort_fails() {
        assert_eq!(advance(HsState::WaitAck, "abort"), Some(HsState::Failed));
        assert!(!ready(HsState::Failed));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
