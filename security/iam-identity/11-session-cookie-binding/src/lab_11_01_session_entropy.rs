//! Lab 11-01 — Session id entropy gate
//!
//! **WHY:** Short/predictable session ids enable fixation and guessing.
//! **WORKED EXAMPLE:** Require min byte length + charset diversity sketch.
//! **HARD MODE:** Wipe; rebuild entropy_ok.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

pub fn entropy_ok(session_id: &str, min_bytes: usize) -> Result<(), &'static str> {
    if session_id.len() < min_bytes {
        return Err("too_short");
    }
    let has_alpha = session_id.chars().any(|c| c.is_ascii_alphabetic());
    let has_digit = session_id.chars().any(|c| c.is_ascii_digit());
    if !(has_alpha && has_digit) {
        return Err("low_diversity");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_strong_rejects_weak() {
        assert!(entropy_ok("a1b2c3d4e5f6g7h8", 16).is_ok());
        assert!(entropy_ok("short", 16).is_err());
        assert!(entropy_ok("abcdefghijklmnop", 16).is_err());
    }
}
