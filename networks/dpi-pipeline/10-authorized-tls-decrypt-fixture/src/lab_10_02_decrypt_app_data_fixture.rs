//! Lab 10-02 — Decrypt synthetic app-data fixture
//!
//! **WHY:** Teaching decrypt uses XOR with lab key — not real TLS MITM.
//! **WORKED EXAMPLE:** Synthetic ciphertext = plaintext XOR keystream.
//! **HARD MODE:** Wipe; rebuild `decrypt_fixture`.
//! AUTHORIZED LAB KEY ONLY — document: synthetic fixture, not wire TLS.

use crate::lab_10_01_lab_key_fixture::{lab_key_usable, LabKey, LabKeyError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecryptError {
    Key(LabKeyError),
}

impl From<LabKeyError> for DecryptError {
    fn from(e: LabKeyError) -> Self {
        DecryptError::Key(e)
    }
}

/// Teaching decrypt for synthetic fixtures (XOR). NOT RFC 8446 crypto.
pub fn decrypt_fixture(key: &LabKey, ciphertext: &[u8]) -> Result<Vec<u8>, DecryptError> {
    lab_key_usable(key)?;
    let mut out = Vec::with_capacity(ciphertext.len());
    for (i, b) in ciphertext.iter().enumerate() {
        out.push(b ^ key.bytes[i % key.bytes.len()]);
    }
    Ok(out)
}

pub fn encrypt_fixture(key: &LabKey, plaintext: &[u8]) -> Result<Vec<u8>, DecryptError> {
    decrypt_fixture(key, plaintext) // XOR symmetric
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_10_01_lab_key_fixture::AUTHORIZED_LAB_KEY_ID;

    #[test]
    fn roundtrip_synthetic_app_data() {
        let key = LabKey {
            id: AUTHORIZED_LAB_KEY_ID.into(),
            bytes: b"AUTHORIZED-LAB-KEY-MATERIAL!!!!".to_vec(),
        };
        let pt = b"GET / HTTP/1.1\r\nHost: lab\r\n\r\n";
        let ct = encrypt_fixture(&key, pt).unwrap();
        assert_ne!(ct, pt);
        let out = decrypt_fixture(&key, &ct).unwrap();
        assert_eq!(out, pt);
    }
}
