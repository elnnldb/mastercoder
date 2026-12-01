//! Lab 07-01 — Bitfield have piece
//!
//! **WHY:** Bitfields must bounds-check piece indices.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn have_piece(bits: &[u8], piece: usize, piece_count: usize) -> Result<bool, &'static str> {
    if piece >= piece_count {
        return Err("piece-oor");
    }
    let byte = piece / 8;
    let bit = piece % 8;
    if byte >= bits.len() {
        return Err("bitfield-short");
    }
    Ok((bits[byte] >> (7 - bit)) & 1 == 1)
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
    fn reads_bit() {
        let bf = [0b1000_0000u8];
        assert!(have_piece(&bf, 0, 8).unwrap());
        assert!(!have_piece(&bf, 1, 8).unwrap());
    }

    #[test]
    fn rejects_piece() {
        assert_eq!(have_piece(&[0], 9, 8), Err("piece-oor"));
    }

    #[test]
    fn short_field() {
        assert_eq!(have_piece(&[], 0, 8), Err("bitfield-short"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
