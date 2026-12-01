//! Lab 00-01 — Secret vs key vs cert
//!
//! **WHY:** Mixing these terms causes wrong controls (e.g. logging a key as "config").
//! **WORKED EXAMPLE:** classify Material by kind; reject unknown.
//! **HARD MODE:** Wipe; rebuild classifier from MaterialKind alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialKind {
    Secret, // password, API token, shared secret
    Key,    // cryptographic key material (symmetric/asymmetric)
    Cert,   // public certificate / trust material
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
    pub label: String,
    pub kind: MaterialKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassError {
    UnknownKind,
}

pub fn classify(label: &str, kind: MaterialKind) -> Result<Material, ClassError> {
    if label.trim().is_empty() {
        return Err(ClassError::UnknownKind);
    }
    Ok(Material {
        label: label.to_string(),
        kind,
    })
}

pub fn is_confidential(m: &Material) -> bool {
    matches!(m.kind, MaterialKind::Secret | MaterialKind::Key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_secret() {
        let m = classify("db-password", MaterialKind::Secret).unwrap();
        assert_eq!(m.kind, MaterialKind::Secret);
        assert!(is_confidential(&m));
    }

    #[test]
    fn cert_is_not_secret_material() {
        let m = classify("leaf.pem", MaterialKind::Cert).unwrap();
        assert!(!is_confidential(&m));
    }

    #[test]
    fn empty_label_rejected() {
        assert_eq!(classify("  ", MaterialKind::Key), Err(ClassError::UnknownKind));
    }
}
