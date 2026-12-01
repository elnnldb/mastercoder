//! Lab 13-02 — clock skew + RNG failure
//!
//! **WHY:** Token expiry assumes synced clocks. CSPRNG failure must fail closed —
//! never fall back to insecure randomness.
//!
//! **WORKED EXAMPLE:** validity window with skew; require_csprng raises if RNG broken.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::rand::{SecureRandom, SystemRandom};

pub fn in_validity(now: i64, not_before: i64, not_after: i64, skew: i64) -> bool {
    if not_before > not_after {
        return false;
    }
    (not_before - skew) <= now && now <= (not_after + skew)
}

/// Return 32 CSPRNG bytes or error. Never silently weaken.
/// `probe` simulates RNG for tests (`None` → SystemRandom).
pub fn require_csprng(probe: Option<&dyn Fn(usize) -> Result<Vec<u8>, ()>>) -> Result<Vec<u8>, String> {
    let out = if let Some(f) = probe {
        f(32).map_err(|_| "CSPRNG unavailable".to_string())?
    } else {
        let rng = SystemRandom::new();
        let mut buf = vec![0u8; 32];
        rng.fill(&mut buf).map_err(|_| "CSPRNG unavailable".to_string())?;
        buf
    };
    if out.len() < 32 {
        return Err("CSPRNG returned insufficient entropy".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skew_window() {
        assert!(in_validity(100, 90, 110, 5));
        assert!(in_validity(86, 90, 110, 5)); // within skew before
        assert!(!in_validity(80, 90, 110, 5));
        assert!(!in_validity(100, 120, 110, 5)); // inverted
    }

    #[test]
    fn csprng_ok() {
        assert_eq!(require_csprng(None).unwrap().len(), 32);
    }

    #[test]
    fn csprng_fail_closed() {
        let bad = |_: usize| Err(());
        assert!(require_csprng(Some(&bad)).is_err());
        let short = |_: usize| Ok(vec![1u8; 8]);
        assert!(require_csprng(Some(&short)).is_err());
    }
}
