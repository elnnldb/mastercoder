//! Lab 01-01 — Node id validation
//!
//! **WHY:** Malformed node ids poison routing tables.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn validate_node_id(id: &str) -> Result<(), &'static str> {
    if id.is_empty() {
        return Err("empty");
    }
    if id.len() > 64 {
        return Err("too-long");
    }
    if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err("charset");
    }
    Ok(())
}

pub fn fingerprint64(id: &str) -> Result<u64, &'static str> {
    validate_node_id(id)?;
    let mut h: u64 = 0xcbf29ce484222325;
    for b in id.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    Ok(h)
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
    fn valid_ids() {
        assert!(validate_node_id("peer-alpha-1").is_ok());
        assert!(fingerprint64("peer-alpha-1").unwrap() != 0);
    }

    #[test]
    fn reject_bad() {
        assert_eq!(validate_node_id(""), Err("empty"));
        assert_eq!(validate_node_id("a".repeat(65).as_str()), Err("too-long"));
        assert_eq!(validate_node_id("bad id"), Err("charset"));
    }

    #[test]
    fn fingerprint_needs_valid() {
        assert!(fingerprint64("").is_err());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
