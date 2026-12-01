//! Lab 05-01 — Bootstrap list parse
//!
//! **WHY:** Unbounded bootstrap lists are a DoS vector.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn parse_bootstrap(lines: &[&str], max: usize) -> Result<Vec<String>, &'static str> {
    if max == 0 {
        return Err("zero-cap");
    }
    if lines.len() > max {
        return Err("too-many");
    }
    let mut out = Vec::new();
    for line in lines {
        if line.is_empty() {
            return Err("empty-line");
        }
        if !line.contains(':') {
            return Err("missing-port");
        }
        out.push(line.to_string());
    }
    Ok(out)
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
    fn ok_lines() {
        let v = parse_bootstrap(&["127.0.0.1:6881", "10.0.0.1:6881"], 4).unwrap();
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn cap() {
        assert_eq!(parse_bootstrap(&["a:1", "b:2", "c:3"], 2), Err("too-many"));
    }

    #[test]
    fn bad_line() {
        assert_eq!(parse_bootstrap(&["nope"], 3), Err("missing-port"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
