//! Lab 04-01 — token generate
//!
//! **WHY:** Session IDs and API keys need CSPRNG. Never use insecure PRNGs for secrets.
//!
//! **WORKED EXAMPLE:** 32-byte token; uniqueness smoke check.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::rand::{SecureRandom, SystemRandom};

pub fn token_bytes(nbytes: usize) -> Result<Vec<u8>, &'static str> {
    if nbytes < 16 {
        return Err("refusing short tokens");
    }
    let rng = SystemRandom::new();
    let mut out = vec![0u8; nbytes];
    rng.fill(&mut out).map_err(|_| "CSPRNG failure")?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_and_refuse_short() {
        assert!(token_bytes(8).is_err());
        let t = token_bytes(32).unwrap();
        assert_eq!(t.len(), 32);
    }

    #[test]
    fn uniqueness_smoke() {
        let a = token_bytes(32).unwrap();
        let b = token_bytes(32).unwrap();
        assert_ne!(a, b);
    }
}
