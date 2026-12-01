//! Lab 19-01 — curve choice matrix
//!
//! **WHY:** Engineers pick curves for interop, FIPS, and misuse resistance — not
//! by blog fashion. Encode the decision table as data so reviews stay consistent.
//!
//! **WORKED EXAMPLE:** matrix rows for P-256, Ed25519, X25519, and rejects.
//!
//! **HARD MODE:** blank and rebuild in 48h.
//!
//! NOTE: Awareness only — no cryptanalysis / attack code.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveRole {
    Sign,
    Agree,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProdAdvice {
    PreferredGreenfield,
    InteropOrFips,
    AvoidUnlessExpertReview,
    ForbiddenToy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurveChoice {
    pub name: &'static str,
    pub role: CurveRole,
    pub advice: ProdAdvice,
    pub notes: &'static str,
}

/// Canonical teaching matrix for this track (correct-use guidance).
pub fn curve_choice_matrix() -> Vec<CurveChoice> {
    vec![
        CurveChoice {
            name: "Ed25519",
            role: CurveRole::Sign,
            advice: ProdAdvice::PreferredGreenfield,
            notes: "Deterministic signatures; prefer when both ends control the stack",
        },
        CurveChoice {
            name: "X25519",
            role: CurveRole::Agree,
            advice: ProdAdvice::PreferredGreenfield,
            notes: "ECDH via ring::agreement; always HKDF the shared secret",
        },
        CurveChoice {
            name: "P-256",
            role: CurveRole::Both,
            advice: ProdAdvice::InteropOrFips,
            notes: "NIST secp256r1; ECDSA needs fresh CSPRNG nonces; common in TLS/PKI",
        },
        CurveChoice {
            name: "secp256k1",
            role: CurveRole::Both,
            advice: ProdAdvice::AvoidUnlessExpertReview,
            notes: "Domain-specific ecosystems; not a default for general apps",
        },
        CurveChoice {
            name: "toy-rsa-tiny-primes",
            role: CurveRole::Sign,
            advice: ProdAdvice::ForbiddenToy,
            notes: "Teaching only (module 07) — NEVER production",
        },
    ]
}

pub fn advice_for(name: &str) -> Option<ProdAdvice> {
    curve_choice_matrix()
        .into_iter()
        .find(|c| c.name.eq_ignore_ascii_case(name))
        .map(|c| c.advice)
}

pub fn preferred_greenfield_names() -> Vec<&'static str> {
    curve_choice_matrix()
        .into_iter()
        .filter(|c| c.advice == ProdAdvice::PreferredGreenfield)
        .map(|c| c.name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_covers_core_curves() {
        let names: Vec<_> = curve_choice_matrix().iter().map(|c| c.name).collect();
        assert!(names.contains(&"Ed25519"));
        assert!(names.contains(&"X25519"));
        assert!(names.contains(&"P-256"));
        assert!(names.contains(&"toy-rsa-tiny-primes"));
    }

    #[test]
    fn greenfield_prefers_25519_family() {
        let prefs = preferred_greenfield_names();
        assert!(prefs.contains(&"Ed25519"));
        assert!(prefs.contains(&"X25519"));
        assert!(!prefs.contains(&"P-256"));
    }

    #[test]
    fn p256_is_interop_fips() {
        assert_eq!(advice_for("P-256"), Some(ProdAdvice::InteropOrFips));
    }

    #[test]
    fn teaching_rsa_forbidden() {
        assert_eq!(
            advice_for("toy-rsa-tiny-primes"),
            Some(ProdAdvice::ForbiddenToy)
        );
    }

    #[test]
    fn unknown_curve_returns_none() {
        assert_eq!(advice_for("brainpoolP512t1"), None);
    }
}
