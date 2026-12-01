//! Lab 11-01 — Sybil id flood gate
//!
//! **WHY:** Too many new ids from one neighbor is suspicious.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn sybil_flood(new_ids: u32, window_sec: u32, max_new: u32) -> Result<(), &'static str> {
    if window_sec == 0 {
        return Err("zero-window");
    }
    if new_ids > max_new {
        return Err("flood");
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
    fn allows() {
        assert!(sybil_flood(2, 60, 5).is_ok());
    }

    #[test]
    fn blocks() {
        assert_eq!(sybil_flood(9, 60, 5), Err("flood"));
    }

    #[test]
    fn zero_window() {
        assert_eq!(sybil_flood(1, 0, 1), Err("zero-window"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
