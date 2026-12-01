//! Lab 13-02 — Delivery deny reason
//!
//! **WHY:** Operators need a single actionable failing gate.
//! **HARD MODE:** Wipe; rebuild deny_reason.

pub fn deny_reason(
    deadlines: bool,
    auth: bool,
    max_msg: bool,
    retry_policy: bool,
    breaker: bool,
) -> &'static str {
    if !deadlines {
        return "need-deadlines";
    }
    if !auth {
        return "need-auth";
    }
    if !max_msg {
        return "need-max-msg";
    }
    if !retry_policy {
        return "need-retry-policy";
    }
    if !breaker {
        return "need-breaker";
    }
    "ok"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons() {
        assert_eq!(deny_reason(false, true, true, true, true), "need-deadlines");
        assert_eq!(deny_reason(true, true, true, true, true), "ok");
    }
}
