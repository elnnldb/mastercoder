//! Lab 02-02 — Verify evidence bag digest
//!
//! **WHY:** Acquisition and re-hash must match or the bag is suspect.
//! **HARD MODE:** Rebuild hex compare + verify gate.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_02_01_sha256_bag_digest::sha256_hex;

pub fn verify_bag(bag: &[u8], expected_hex: &str) -> bool {
    let got = sha256_hex(bag);
    if got.len() != expected_hex.len() {
        return false;
    }
    got.bytes()
        .zip(expected_hex.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches() {
        let bag = b"BAG-BYTES";
        let h = sha256_hex(bag);
        assert!(verify_bag(bag, &h));
    }

    #[test]
    fn mismatch() {
        assert!(!verify_bag(b"BAG", &"0".repeat(64)));
    }
}
