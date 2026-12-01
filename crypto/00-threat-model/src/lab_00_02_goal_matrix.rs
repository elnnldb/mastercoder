//! Lab 00-02 — crypto goal matrix
//!
//! **WHY:** Confidentiality ≠ authenticity. Pick primitives that match the goal.
//!
//! **WORKED EXAMPLE:** map goals to primitive families (hash/MAC/AEAD/sign/KDF).
//!
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Goal {
    Confidentiality,
    Integrity,
    Authenticity,
    Freshness,
    KeyStretching,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrimitiveFamily {
    Hash,
    Mac,
    Aead,
    Signature,
    Kdf,
    Rng,
}

pub fn primitives_for(goal: Goal) -> Vec<PrimitiveFamily> {
    use PrimitiveFamily::*;
    match goal {
        Goal::Confidentiality => vec![Aead],
        Goal::Integrity => vec![Hash, Mac, Aead, Signature],
        Goal::Authenticity => vec![Mac, Aead, Signature],
        Goal::Freshness => vec![Aead, Mac], // with nonce/timestamp binding
        Goal::KeyStretching => vec![Kdf],
    }
}

/// Single preferred family for teaching defaults.
pub fn recommend(goal: Goal) -> PrimitiveFamily {
    use PrimitiveFamily::*;
    match goal {
        Goal::Confidentiality => Aead,
        Goal::Integrity => Mac,
        Goal::Authenticity => Mac,
        Goal::Freshness => Aead,
        Goal::KeyStretching => Kdf,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confidentiality_prefers_aead() {
        assert_eq!(recommend(Goal::Confidentiality), PrimitiveFamily::Aead);
        assert!(primitives_for(Goal::Confidentiality).contains(&PrimitiveFamily::Aead));
    }

    #[test]
    fn integrity_includes_hash() {
        assert!(primitives_for(Goal::Integrity).contains(&PrimitiveFamily::Hash));
    }

    #[test]
    fn key_stretching_is_kdf() {
        assert_eq!(recommend(Goal::KeyStretching), PrimitiveFamily::Kdf);
    }
}
