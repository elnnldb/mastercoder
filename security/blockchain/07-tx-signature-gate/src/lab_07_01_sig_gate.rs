//! Lab 07-01 — toy HMAC signature gate with key-id allowlist
//!
//! **WHY:** Production uses ed25519/secp256k1; this lab is a **host façade** with
//! a toy HMAC-like tag (FNV keyed) so we practice fail-closed verify without
//! shipping real crypto or mainnet keys. **TOY CRYPTO — not for production.**
//! **WORKED EXAMPLE:** allowlisted key_id signs payload → verify Ok; wrong tag → BadSig.

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SigErr {
    KeyNotAllowlisted(String),
    EmptyPayload,
    EmptyTag,
    BadSig,
    UnknownKeyId,
}

/// **Toy** keyed digest: not HMAC-SHA2. Lab / host-façade only.
pub fn toy_mac(key: &[u8], payload: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in key {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash ^= 0x9e3779b97f4a7c15;
    for &b in payload {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

#[derive(Debug, Default, Clone)]
pub struct SigGate {
    allowlist: HashSet<String>,
    keys: HashMap<String, Vec<u8>>,
}

impl SigGate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn allow(&mut self, key_id: impl Into<String>, key: Vec<u8>) {
        let id = key_id.into();
        self.allowlist.insert(id.clone());
        self.keys.insert(id, key);
    }

    pub fn sign(&self, key_id: &str, payload: &[u8]) -> Result<String, SigErr> {
        if payload.is_empty() {
            return Err(SigErr::EmptyPayload);
        }
        if !self.allowlist.contains(key_id) {
            return Err(SigErr::KeyNotAllowlisted(key_id.to_string()));
        }
        let key = self.keys.get(key_id).ok_or(SigErr::UnknownKeyId)?;
        Ok(toy_mac(key, payload))
    }

    /// Fail closed: missing allowlist, empty tag, or mismatch → Err.
    pub fn verify(&self, key_id: &str, payload: &[u8], tag: &str) -> Result<(), SigErr> {
        if tag.is_empty() {
            return Err(SigErr::EmptyTag);
        }
        if payload.is_empty() {
            return Err(SigErr::EmptyPayload);
        }
        if !self.allowlist.contains(key_id) {
            return Err(SigErr::KeyNotAllowlisted(key_id.to_string()));
        }
        let expected = self.sign(key_id, payload)?;
        if expected == tag {
            Ok(())
        } else {
            Err(SigErr::BadSig)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlisted_sign_verify_roundtrip() {
        let mut g = SigGate::new();
        g.allow("k1", b"secret-sim".to_vec());
        let tag = g.sign("k1", b"transfer:1").unwrap();
        g.verify("k1", b"transfer:1", &tag).unwrap();
    }

    #[test]
    fn fail_closed_on_bad_sig_and_unknown_key() {
        let mut g = SigGate::new();
        g.allow("k1", b"secret-sim".to_vec());
        let tag = g.sign("k1", b"transfer:1").unwrap();
        assert_eq!(
            g.verify("k1", b"transfer:1", "deadbeef"),
            Err(SigErr::BadSig)
        );
        assert_eq!(
            g.verify("k1", b"transfer:2", &tag),
            Err(SigErr::BadSig)
        );
        assert!(matches!(
            g.verify("k2", b"transfer:1", &tag),
            Err(SigErr::KeyNotAllowlisted(_))
        ));
        assert_eq!(g.verify("k1", b"x", ""), Err(SigErr::EmptyTag));
        assert_eq!(g.sign("k1", b""), Err(SigErr::EmptyPayload));
    }
}
