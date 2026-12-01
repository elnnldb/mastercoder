//! Lab 19-02 — public-key validation checklist + misuse awareness
//!
//! **WHY:** Network-supplied ECC public keys and ECDSA nonces are classic footguns.
//! Capture the checklist as data/tests so reviews are explicit — no attack demos.
//!
//! **WORKED EXAMPLE:** checklist items + awareness facts asserted in tests.
//!
//! **HARD MODE:** blank and rebuild in 48h.
//!
//! NOTE: Awareness / correct-use only. No small-subgroup attacks, no nonce recovery.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckSeverity {
    Must,
    Should,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PubkeyCheck {
    pub id: &'static str,
    pub severity: CheckSeverity,
    pub description: &'static str,
}

/// Checklist before accepting a peer ECC public key from the network.
pub fn pubkey_validation_checklist() -> Vec<PubkeyCheck> {
    vec![
        PubkeyCheck {
            id: "length-encoding",
            severity: CheckSeverity::Must,
            description: "Reject wrong length / unexpected encoding (e.g. P-256 uncompressed = 65 bytes with 0x04)",
        },
        PubkeyCheck {
            id: "library-parse",
            severity: CheckSeverity::Must,
            description: "Parse/verify via vetted API (ring UnparsedPublicKey / agreement) — fail closed on error",
        },
        PubkeyCheck {
            id: "on-curve-order",
            severity: CheckSeverity::Must,
            description: "Rely on library full/partial public-key validation (on-curve, not infinity, order checks as applicable)",
        },
        PubkeyCheck {
            id: "algorithm-match",
            severity: CheckSeverity::Must,
            description: "Algorithm OID/curve must match the negotiated protocol (no silent downgrade)",
        },
        PubkeyCheck {
            id: "pin-or-pki",
            severity: CheckSeverity::Should,
            description: "Bind identity via cert/PKI, TOFU pin, or out-of-band fingerprint — raw key bytes alone are not identity",
        },
        PubkeyCheck {
            id: "no-diy-math",
            severity: CheckSeverity::Must,
            description: "Do not implement custom curve arithmetic for production validation claims",
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MisuseFact {
    pub id: &'static str,
    pub fact: &'static str,
    pub correct_use: &'static str,
}

/// Awareness facts: small-subgroup / ECDSA nonce reuse — defensive framing only.
pub fn ecc_misuse_awareness() -> Vec<MisuseFact> {
    vec![
        MisuseFact {
            id: "ecdsa-nonce-reuse",
            fact: "Reusing an ECDSA nonce (k) across two signatures on the same key can leak the private key",
            correct_use: "Use ring (or OS crypto) which derives/consumes fresh CSPRNG nonces per sign; never supply a fixed k",
        },
        MisuseFact {
            id: "ecdsa-weak-rng",
            fact: "Biased or low-entropy ECDSA nonces also leak key material over time",
            correct_use: "Fail closed if CSPRNG fails; do not fall back to weak RNG for signatures",
        },
        MisuseFact {
            id: "small-subgroup",
            fact: "Some curves/ECDH setups can leak info if peer keys of small order are accepted without validation",
            correct_use: "Use X25519/P-256 via ring agreement/signature APIs that validate; do not DIY subgroup checks for prod claims",
        },
        MisuseFact {
            id: "raw-ecdh-as-key",
            fact: "Using raw ECDH shared bytes directly as an AEAD key skips entropy extraction and domain separation",
            correct_use: "Always HKDF (or equivalent) with protocol labels after agreement (see module 18)",
        },
    ]
}

pub fn must_check_ids() -> Vec<&'static str> {
    pubkey_validation_checklist()
        .into_iter()
        .filter(|c| c.severity == CheckSeverity::Must)
        .map(|c| c.id)
        .collect()
}

pub fn awareness_ids() -> Vec<&'static str> {
    ecc_misuse_awareness().into_iter().map(|f| f.id).collect()
}

/// Tiny helper: P-256 uncompressed length expected by this track's labs.
pub fn expected_p256_uncompressed_len() -> usize {
    65
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::rand::SystemRandom;
    use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_ASN1_SIGNING};

    #[test]
    fn checklist_has_required_musts() {
        let musts = must_check_ids();
        for id in [
            "length-encoding",
            "library-parse",
            "on-curve-order",
            "algorithm-match",
            "no-diy-math",
        ] {
            assert!(musts.contains(&id), "missing must: {id}");
        }
    }

    #[test]
    fn awareness_covers_nonce_and_subgroup() {
        let ids = awareness_ids();
        assert!(ids.contains(&"ecdsa-nonce-reuse"));
        assert!(ids.contains(&"small-subgroup"));
        assert!(ids.contains(&"raw-ecdh-as-key"));
    }

    #[test]
    fn every_awareness_fact_has_correct_use() {
        for fact in ecc_misuse_awareness() {
            assert!(!fact.fact.is_empty());
            assert!(!fact.correct_use.is_empty());
        }
    }

    #[test]
    fn ring_p256_pubkey_matches_expected_len() {
        // Demonstrates checklist item length-encoding against a real ring key.
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng).unwrap();
        let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &rng)
            .unwrap();
        assert_eq!(
            kp.public_key().as_ref().len(),
            expected_p256_uncompressed_len()
        );
        assert_eq!(kp.public_key().as_ref()[0], 0x04);
    }

    #[test]
    fn wrong_length_pubkey_is_rejected_by_policy_helper() {
        fn looks_like_p256_uncompressed(pk: &[u8]) -> bool {
            pk.len() == expected_p256_uncompressed_len() && pk.first() == Some(&0x04)
        }
        assert!(!looks_like_p256_uncompressed(&[0x04, 0x01]));
        assert!(!looks_like_p256_uncompressed(&vec![0x02; 65]));
        assert!(looks_like_p256_uncompressed(
            &([0x04u8].iter().copied().chain([0u8; 64]).collect::<Vec<_>>())
        ));
    }
}
