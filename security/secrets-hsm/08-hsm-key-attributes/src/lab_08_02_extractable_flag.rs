//! Lab 08-02 — Extractable flag gate
//!
//! **WHY:** Non-extractable keys may be used (sign/encrypt) but not wrapped out.
//! **WORKED EXAMPLE:** wrap_out requires extractable=true; use_in_hsm always ok if present.
//! **HARD MODE:** Wipe; rebuild gates from KeyAttrs alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyAttrs {
    pub label: String,
    pub sensitive: bool,
    pub extractable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttrError {
    NotExtractable,
}

pub fn wrap_out_allowed(attrs: &KeyAttrs) -> Result<(), AttrError> {
    if attrs.extractable {
        Ok(())
    } else {
        Err(AttrError::NotExtractable)
    }
}

pub fn use_inside_hsm_allowed(_attrs: &KeyAttrs) -> bool {
    true // presence implies usable for in-token ops in this sketch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_extractable_blocks_wrap_out() {
        let a = KeyAttrs {
            label: "kek".into(),
            sensitive: true,
            extractable: false,
        };
        assert_eq!(wrap_out_allowed(&a), Err(AttrError::NotExtractable));
        assert!(use_inside_hsm_allowed(&a));
    }

    #[test]
    fn extractable_allows_wrap() {
        let a = KeyAttrs {
            label: "dek".into(),
            sensitive: true,
            extractable: true,
        };
        assert_eq!(wrap_out_allowed(&a), Ok(()));
    }
}
