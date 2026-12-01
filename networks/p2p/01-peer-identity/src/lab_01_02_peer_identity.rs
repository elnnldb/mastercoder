//! Lab 01-02 — Node id ordering
//!
//! **WHY:** Consistent ordering enables deterministic leader sketches.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn id_distance(a: &str, b: &str) -> Result<u32, &'static str> {
    if a.is_empty() || b.is_empty() {
        return Err("empty");
    }
    let (x, y) = if a <= b { (a, b) } else { (b, a) };
    let mut d = 0u32;
    for (ca, cb) in x.bytes().zip(y.bytes()) {
        d = d.wrapping_add((ca ^ cb) as u32);
    }
    d = d.wrapping_add(y.len().saturating_sub(x.len()) as u32);
    Ok(d)
}

pub fn closer<'a>(a: &'a str, b: &'a str, target: &str) -> Result<&'a str, &'static str> {
    let da = id_distance(a, target)?;
    let db = id_distance(b, target)?;
    Ok(if da <= db { a } else { b })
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
    fn distance_symmetric() {
        assert_eq!(id_distance("aa", "ab").unwrap(), id_distance("ab", "aa").unwrap());
    }

    #[test]
    fn closer_pick() {
        assert_eq!(closer("peer-a", "peer-z", "peer-b").unwrap(), "peer-a");
    }

    #[test]
    fn empty_fail() {
        assert!(id_distance("", "x").is_err());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
