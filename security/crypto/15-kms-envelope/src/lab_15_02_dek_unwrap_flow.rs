//! Lab 15-02 — DEK unwrap flow
//!
//! **WHY:** Open path: unwrap DEK via KMS → open data. Fail closed if wrap invalid.
//!
//! **WORKED EXAMPLE:** envelope_open helper.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use crate::lab_15_01_envelope_wrap::FakeKms;
use m05_aead::lab_05_01_aead_interface::Aead;
use m05_aead::lab_05_02_teaching_hmac_xor::TeachingHmacXorAead;

pub fn envelope_open(kms: &FakeKms, wrapped_dek: &[u8], ct: &[u8]) -> Result<Vec<u8>, String> {
    let dek = kms.unwrap_dek(wrapped_dek)?;
    TeachingHmacXorAead::new(dek)?.open(ct, b"data")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_15_01_envelope_wrap::envelope_seal;

    #[test]
    fn seal_then_open() {
        let kms = FakeKms::new([0x22u8; 32]).unwrap();
        let (w, ct) = envelope_seal(&kms, b"payload").unwrap();
        assert_eq!(envelope_open(&kms, &w, &ct).unwrap(), b"payload");
    }

    #[test]
    fn bad_wrap_fails_closed() {
        let kms = FakeKms::new([0x22u8; 32]).unwrap();
        let (mut w, ct) = envelope_seal(&kms, b"payload").unwrap();
        w[20] ^= 0x01;
        assert!(envelope_open(&kms, &w, &ct).is_err());
    }
}
