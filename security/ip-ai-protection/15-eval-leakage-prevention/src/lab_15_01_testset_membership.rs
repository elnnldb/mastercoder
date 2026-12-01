//! Lab 15-01 — Test-set membership check
//!
//! **WHY:** Eval leakage / contamination invalidates claims and can leak held-out IP.
//! **WORKED EXAMPLE:** Membership of item hash in synthetic test-set set.
//! **HARD MODE:** Wipe; rebuild item_hash + in_testset.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.
//! FIDELITY: synthetic hash membership — not a production contamination auditor.

pub fn item_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn in_testset(item: &str, test_hashes: &[u64]) -> bool {
    test_hashes.contains(&item_hash(item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membership() {
        let t = [item_hash("held-out-1")];
        assert!(in_testset("held-out-1", &t));
        assert!(!in_testset("train-x", &t));
    }
}
