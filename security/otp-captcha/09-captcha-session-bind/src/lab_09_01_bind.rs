//! Lab 09-01 — Bind CAPTCHA solve to session
//! Failure modes: expired · wrong-hash · session-mismatch · unbound

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone)]
pub struct Issued {
    pub challenge_id: String,
    pub session_id: String,
    pub expires_at: u64,
    pub answer_hash: u64,
    pub solved: bool,
}

pub fn hash_answer(answer: &str, nonce: u64) -> u64 {
    let mut h = DefaultHasher::new();
    answer.hash(&mut h);
    nonce.hash(&mut h);
    h.finish()
}

pub fn verify_bound(
    issued: &mut Issued,
    session_id: &str,
    answer: &str,
    nonce: u64,
    now: u64,
) -> Result<(), &'static str> {
    if issued.solved { return Err("already-solved"); }
    if now > issued.expires_at { return Err("expired"); }
    if issued.session_id != session_id { return Err("session-mismatch"); }
    if hash_answer(answer, nonce) != issued.answer_hash { return Err("wrong-hash"); }
    issued.solved = true;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bind_ok() {
        let mut iss = Issued {
            challenge_id: "c1".into(),
            session_id: "s1".into(),
            expires_at: 200,
            answer_hash: hash_answer("ZX9Q", 7),
            solved: false,
        };
        assert!(verify_bound(&mut iss, "s1", "ZX9Q", 7, 100).is_ok());
        assert_eq!(verify_bound(&mut iss, "s1", "ZX9Q", 7, 100), Err("already-solved"));
    }
    #[test]
    fn failures() {
        let mut iss = Issued {
            challenge_id: "c1".into(), session_id: "s1".into(), expires_at: 50,
            answer_hash: hash_answer("ZX9Q", 7), solved: false,
        };
        assert_eq!(verify_bound(&mut iss, "s1", "ZX9Q", 7, 100), Err("expired"));
        iss.expires_at = 200;
        assert_eq!(verify_bound(&mut iss, "other", "ZX9Q", 7, 100), Err("session-mismatch"));
        assert_eq!(verify_bound(&mut iss, "s1", "NOPE", 7, 100), Err("wrong-hash"));
    }
}
