//! Lab 05-02 — Dial policy
//!
//! **WHY:** Dial storms exhaust file descriptors.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn may_dial(already: u32, max_parallel: u32, healthy: bool) -> Result<(), &'static str> {
    if !healthy {
        return Err("unhealthy");
    }
    if max_parallel == 0 {
        return Err("zero-cap");
    }
    if already >= max_parallel {
        return Err("at-cap");
    }
    Ok(())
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
    fn allows_under_cap() {
        assert!(may_dial(1, 3, true).is_ok());
    }

    #[test]
    fn blocks_at_cap() {
        assert_eq!(may_dial(3, 3, true), Err("at-cap"));
    }

    #[test]
    fn unhealthy() {
        assert_eq!(may_dial(0, 3, false), Err("unhealthy"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
