//! Lab 10-01 — IEEE 1609.2 certificate type
//!
//! **WHY:** Explicit vs implicit certs change verification data shape.
//! **WORKED EXAMPLE:** Enum CertType; gate which fields required.
//! **HARD MODE:** Wipe; rebuild CertType + required_fields alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertType {
    Explicit,
    Implicit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSet {
    pub has_verification_key: bool,
    pub has_reconstruction_value: bool,
}

pub fn required_fields(t: CertType) -> FieldSet {
    match t {
        CertType::Explicit => FieldSet {
            has_verification_key: true,
            has_reconstruction_value: false,
        },
        CertType::Implicit => FieldSet {
            has_verification_key: false,
            has_reconstruction_value: true,
        },
    }
}

pub fn shape_ok(t: CertType, f: &FieldSet) -> bool {
    let need = required_fields(t);
    f.has_verification_key == need.has_verification_key
        && f.has_reconstruction_value == need.has_reconstruction_value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_needs_key() {
        let f = FieldSet {
            has_verification_key: true,
            has_reconstruction_value: false,
        };
        assert!(shape_ok(CertType::Explicit, &f));
    }

    #[test]
    fn implicit_wrong_shape() {
        let f = FieldSet {
            has_verification_key: true,
            has_reconstruction_value: false,
        };
        assert!(!shape_ok(CertType::Implicit, &f));
    }
}
