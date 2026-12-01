//! Lab 13-02 — Delivery deny reason
//!
//! **WHY:** Operators need a single actionable failing gate.
//! **WORKED EXAMPLE:** First failing flag wins; "ok" only when all green.
//! **HARD MODE:** Wipe; rebuild deny_reason ordering.
//! Host façade — release checklist, not a cloud console.

use crate::lab_13_01_gate::RpcShipFlags;

pub fn deny_reason(f: RpcShipFlags) -> &'static str {
    if !f.deadlines {
        return "need-deadlines";
    }
    if !f.auth {
        return "need-auth";
    }
    if !f.max_msg {
        return "need-max-msg";
    }
    if !f.retry_policy {
        return "need-retry-policy";
    }
    if !f.breaker {
        return "need-breaker";
    }
    "ok"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> RpcShipFlags {
        RpcShipFlags {
            deadlines: true,
            auth: true,
            max_msg: true,
            retry_policy: true,
            breaker: true,
        }
    }

    #[test]
    fn ok_when_complete() {
        assert_eq!(deny_reason(all()), "ok");
    }

    #[test]
    fn first_failure_wins() {
        let mut f = all();
        f.deadlines = false;
        f.auth = false;
        assert_eq!(deny_reason(f), "need-deadlines");
        f.deadlines = true;
        assert_eq!(deny_reason(f), "need-auth");
        f.auth = true;
        f.breaker = false;
        assert_eq!(deny_reason(f), "need-breaker");
    }
}
