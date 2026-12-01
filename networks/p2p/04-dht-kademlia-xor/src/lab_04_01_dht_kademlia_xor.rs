//! Lab 04-01 — XOR distance
//!
//! **WHY:** Kademlia routes by XOR closeness.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn xor_distance(a: &[u8], b: &[u8]) -> Result<Vec<u8>, &'static str> {
    if a.len() != b.len() || a.is_empty() {
        return Err("len-mismatch");
    }
    Ok(a.iter().zip(b).map(|(x, y)| x ^ y).collect())
}

pub fn closer<'a>(a: &'a [u8], b: &'a [u8], target: &[u8]) -> Result<&'a [u8], &'static str> {
    let da = xor_distance(a, target)?;
    let db = xor_distance(b, target)?;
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
    fn xor_works() {
        assert_eq!(xor_distance(&[0xff, 0x00], &[0x0f, 0x00]).unwrap(), vec![0xf0, 0x00]);
    }

    #[test]
    fn closer_to_target() {
        let t = [0u8; 4];
        let a = [0u8, 0, 0, 1];
        let b = [1u8, 0, 0, 0];
        assert_eq!(closer(&a, &b, &t).unwrap(), &a[..]);
    }

    #[test]
    fn len_fail() {
        assert!(xor_distance(&[1], &[1, 2]).is_err());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
