//! Lab 14-01 — revision pin
//!
//! **WHY:** Rollbacks need an immutable revision pin.
//! **WORKED EXAMPLE:** Store last-known-good digest.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionPin {
    pub service: String,
    pub digest: String,
}

pub fn pin(service: &str, digest: &str) -> Option<RevisionPin> {
    if service.is_empty() || digest.is_empty() {
        return None;
    }
    Some(RevisionPin {
        service: service.into(),
        digest: digest.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins() {
        let p = pin("api", "sha256:abc").unwrap();
        assert_eq!(p.digest, "sha256:abc");
        assert!(pin("", "x").is_none());
    }
}

