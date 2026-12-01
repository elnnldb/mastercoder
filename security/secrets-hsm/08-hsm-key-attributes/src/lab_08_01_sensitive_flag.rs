//! Lab 08-01 — Sensitive flag gate
//!
//! **WHY:** CKA_SENSITIVE means key value must not leave the token in clear.
//! **WORKED EXAMPLE:** export_clear fails when sensitive=true.
//! **HARD MODE:** Wipe; rebuild export_clear from KeyAttrs alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyAttrs {
    pub label: String,
    pub sensitive: bool,
    pub extractable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttrError {
    SensitiveBlocked,
}

/// Correct-use gate: never return clear key material when sensitive.
pub fn export_clear_allowed(attrs: &KeyAttrs) -> Result<(), AttrError> {
    if attrs.sensitive {
        Err(AttrError::SensitiveBlocked)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_blocks_export() {
        let a = KeyAttrs {
            label: "kek".into(),
            sensitive: true,
            extractable: false,
        };
        assert_eq!(export_clear_allowed(&a), Err(AttrError::SensitiveBlocked));
    }

    #[test]
    fn non_sensitive_ok() {
        let a = KeyAttrs {
            label: "pub".into(),
            sensitive: false,
            extractable: true,
        };
        assert_eq!(export_clear_allowed(&a), Ok(()));
    }
}
