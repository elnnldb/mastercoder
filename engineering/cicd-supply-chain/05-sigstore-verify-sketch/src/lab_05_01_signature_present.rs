//! Lab 05-01 — signature present
//!
//! **WHY:** Sigstore verify starts with: is a signature present?
//! **WORKED EXAMPLE:** Structural presence check — no crypto forge.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedArtifact {
    pub digest: String,
    pub signature_b64: Option<String>,
}

pub fn signature_present(a: &SignedArtifact) -> bool {
    a.signature_b64.as_ref().map(|s| !s.is_empty()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn present() {
        let a = SignedArtifact {
            digest: "d".into(),
            signature_b64: Some("AAAA".into()),
        };
        assert!(signature_present(&a));
    }

    #[test]
    fn absent() {
        let a = SignedArtifact {
            digest: "d".into(),
            signature_b64: None,
        };
        assert!(!signature_present(&a));
        let a2 = SignedArtifact {
            digest: "d".into(),
            signature_b64: Some(String::new()),
        };
        assert!(!signature_present(&a2));
    }
}

