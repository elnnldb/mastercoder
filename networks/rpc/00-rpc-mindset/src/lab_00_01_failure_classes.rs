//! Lab 00-01 — RPC failure classes
//!
//! **WHY:** Collapsing all errors into "failed" causes wrong retries.
//! **HARD MODE:** Wipe; rebuild classification.
//! Host façade — no live cluster.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RpcFail {
    Timeout,
    Unavailable,
    Application,
    Cancelled,
}

pub fn classify(kind: &str) -> Option<RpcFail> {
    match kind {
        "timeout" | "DEADLINE_EXCEEDED" => Some(RpcFail::Timeout),
        "unavailable" | "UNAVAILABLE" => Some(RpcFail::Unavailable),
        "cancelled" | "CANCELLED" => Some(RpcFail::Cancelled),
        "app" | "INVALID_ARGUMENT" | "FAILED_PRECONDITION" => Some(RpcFail::Application),
        _ => None,
    }
}

pub fn may_retry(f: RpcFail) -> bool {
    matches!(f, RpcFail::Timeout | RpcFail::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_deadline() {
        assert_eq!(classify("DEADLINE_EXCEEDED"), Some(RpcFail::Timeout));
        assert!(may_retry(RpcFail::Timeout));
    }

    #[test]
    fn app_errors_no_retry() {
        assert_eq!(classify("INVALID_ARGUMENT"), Some(RpcFail::Application));
        assert!(!may_retry(RpcFail::Application));
    }

    #[test]
    fn unknown_fail_closed() {
        assert!(classify("weird").is_none());
    }
}
