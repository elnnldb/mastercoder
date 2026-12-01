//! Lab 18-01 — X25519 ephemeral key agreement
//!
//! **WHY:** Establish a shared secret over an untrusted channel without a prior
//! shared key. Use `ring::agreement` — not homemade Montgomery ladder code.
//!
//! **WORKED EXAMPLE:** two ephemeral keys agree; both sides get identical material.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey, X25519};
use ring::rand::SystemRandom;

/// Generate an X25519 ephemeral private key + its public key bytes.
pub fn generate_x25519_ephemeral() -> Result<(EphemeralPrivateKey, Vec<u8>), String> {
    let rng = SystemRandom::new();
    let private = EphemeralPrivateKey::generate(&X25519, &rng)
        .map_err(|_| "X25519 ephemeral keygen failed")?;
    let public = private
        .compute_public_key()
        .map_err(|_| "X25519 public compute failed")?;
    Ok((private, public.as_ref().to_vec()))
}

/// Agree using our ephemeral private key and the peer's public key bytes.
/// Returns the raw shared secret (caller must KDF — see lab 18-02).
pub fn x25519_agree(
    my_private: EphemeralPrivateKey,
    peer_public: &[u8],
) -> Result<Vec<u8>, String> {
    let peer = UnparsedPublicKey::new(&X25519, peer_public);
    agreement::agree_ephemeral(my_private, &peer, |key_material| key_material.to_vec())
        .map_err(|_| "X25519 agreement failed".to_string())
}

pub fn x25519_public_key_len() -> usize {
    32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_agree() {
        let (priv_a, pub_a) = generate_x25519_ephemeral().unwrap();
        let (priv_b, pub_b) = generate_x25519_ephemeral().unwrap();

        assert_eq!(pub_a.len(), x25519_public_key_len());
        assert_eq!(pub_b.len(), x25519_public_key_len());

        // Cross agreement: A uses B's public, B uses A's public.
        // Generate a second pair for B's side because agree consumes the private key.
        let (priv_a2, pub_a2) = generate_x25519_ephemeral().unwrap();
        let (priv_b2, pub_b2) = generate_x25519_ephemeral().unwrap();

        let shared_ab = x25519_agree(priv_a2, &pub_b2).unwrap();
        let shared_ba = x25519_agree(priv_b2, &pub_a2).unwrap();
        assert_eq!(shared_ab, shared_ba);
        assert_eq!(shared_ab.len(), 32);

        // Consume the first keys so they are not unused (and prove one-shot works).
        let _ = x25519_agree(priv_a, &pub_b).unwrap();
        let _ = x25519_agree(priv_b, &pub_a).unwrap();
    }

    #[test]
    fn public_keys_differ_across_keygen() {
        let (_, a) = generate_x25519_ephemeral().unwrap();
        let (_, b) = generate_x25519_ephemeral().unwrap();
        assert_ne!(a, b);
    }
}
