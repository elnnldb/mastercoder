//! Lab 15-01 — envelope encryption wrap
//!
//! **WHY:** KMS/HSM holds KEK; data encrypted with ephemeral DEK; DEK wrapped by KEK.
//! Apps never persist raw DEKs next to ciphertext without wrap.
//!
//! **WORKED EXAMPLE:** fake KMS wrap/unwrap using teaching AEAD (**NOT FOR PROD**).
//!
//! **HARD MODE:** blank and rebuild in 48h.
//!
//! NOTE: Teaching wrap only — use cloud KMS / HSM APIs in production.

use m05_aead::lab_05_01_aead_interface::Aead;
use m05_aead::lab_05_02_teaching_hmac_xor::TeachingHmacXorAead;
use ring::rand::{SecureRandom, SystemRandom};

/// NOT FOR PROD — local stand-in for KEK operations.
pub struct FakeKms {
    box_: TeachingHmacXorAead,
}

impl FakeKms {
    pub fn new(kek: impl AsRef<[u8]>) -> Result<Self, String> {
        Ok(Self {
            box_: TeachingHmacXorAead::new(kek)?,
        })
    }

    pub fn wrap_dek(&self, dek: &[u8]) -> Result<Vec<u8>, String> {
        self.box_.seal(dek, b"dek-wrap", None)
    }

    pub fn unwrap_dek(&self, wrapped: &[u8]) -> Result<Vec<u8>, String> {
        self.box_.open(wrapped, b"dek-wrap")
    }
}

pub fn envelope_seal(kms: &FakeKms, plaintext: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
    let rng = SystemRandom::new();
    let mut dek = [0u8; 32];
    rng.fill(&mut dek).map_err(|_| "CSPRNG failure")?;
    let data_box = TeachingHmacXorAead::new(dek)?;
    let ct = data_box.seal(plaintext, b"data", None)?;
    let wrapped = kms.wrap_dek(&dek)?;
    Ok((wrapped, ct))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_produces_blob_pair() {
        let kms = FakeKms::new([0x11u8; 32]).unwrap();
        let (wrapped, ct) = envelope_seal(&kms, b"secret-data").unwrap();
        assert!(wrapped.len() > 32);
        assert!(ct.len() > 16);
        let dek = kms.unwrap_dek(&wrapped).unwrap();
        assert_eq!(dek.len(), 32);
    }
}
