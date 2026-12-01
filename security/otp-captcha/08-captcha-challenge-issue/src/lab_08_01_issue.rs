//! Lab 08-01 — CAPTCHA challenge issuance
//! Failure modes: ttl-zero · empty-site · entropy-short

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Challenge {
    pub id: String,
    pub site: String,
    pub expires_at: u64,
    pub answer_hash: u64,
}

pub fn issue(site: &str, answer: &str, now: u64, ttl: u64, nonce: u64) -> Result<Challenge, &'static str> {
    if site.is_empty() { return Err("empty-site"); }
    if answer.len() < 4 { return Err("entropy-short"); }
    if ttl == 0 { return Err("ttl-zero"); }
    let mut h = DefaultHasher::new();
    answer.hash(&mut h);
    nonce.hash(&mut h);
    let answer_hash = h.finish();
    Ok(Challenge {
        id: format!("{site}:{nonce}"),
        site: site.into(),
        expires_at: now.saturating_add(ttl),
        answer_hash,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn issues() {
        let c = issue("signup", "AB7K", 1000, 120, 9).unwrap();
        assert_eq!(c.expires_at, 1120);
        assert!(c.id.contains("signup"));
    }
    #[test]
    fn rejects() {
        assert_eq!(issue("", "ABCD", 0, 1, 1), Err("empty-site"));
        assert_eq!(issue("s", "AB", 0, 1, 1), Err("entropy-short"));
        assert_eq!(issue("s", "ABCD", 0, 0, 1), Err("ttl-zero"));
    }
}
