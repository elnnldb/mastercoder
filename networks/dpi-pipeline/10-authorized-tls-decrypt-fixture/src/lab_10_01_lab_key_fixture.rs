//! Lab 10-01 — AUTHORIZED LAB KEY fixture gate
//!
//! **WHY:** Decrypt paths must refuse keys not marked lab-authorized.
//! **WORKED EXAMPLE:** Only `AUTHORIZED_LAB_KEY` id passes the gate.
//! **HARD MODE:** Wipe; rebuild `lab_key_usable`.
//! AUTHORIZED LAB KEY ONLY — never production MITM material.

pub const AUTHORIZED_LAB_KEY_ID: &str = "AUTHORIZED_LAB_KEY";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabKey {
    pub id: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabKeyError {
    NotAuthorizedLabKey,
    EmptyKey,
}

pub fn lab_key_usable(key: &LabKey) -> Result<(), LabKeyError> {
    if key.id != AUTHORIZED_LAB_KEY_ID {
        return Err(LabKeyError::NotAuthorizedLabKey);
    }
    if key.bytes.is_empty() {
        return Err(LabKeyError::EmptyKey);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_authorized_lab_key() {
        let ok = LabKey {
            id: AUTHORIZED_LAB_KEY_ID.into(),
            bytes: b"lab-secret-32-bytes!!!!!!!!!!!!!".to_vec(),
        };
        assert_eq!(lab_key_usable(&ok), Ok(()));
        let bad = LabKey {
            id: "prod-key".into(),
            bytes: b"x".to_vec(),
        };
        assert_eq!(
            lab_key_usable(&bad),
            Err(LabKeyError::NotAuthorizedLabKey)
        );
    }
}
