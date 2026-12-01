//! Lab 12-02 — tamper reject oracle
//!
//! **WHY:** Authentication must fail closed on bit flips.
//!
//! **WORKED EXAMPLE:** flip a ciphertext byte; open must fail.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use m05_aead::lab_05_01_aead_interface::Aead;
use m05_aead::lab_05_02_teaching_hmac_xor::TeachingHmacXorAead;

pub fn tamper_is_rejected(msg: &[u8]) -> bool {
    let box_ = TeachingHmacXorAead::new([b'p'; 32]).expect("key");
    let mut blob = box_.seal(msg, b"a", None).expect("seal");
    // flip a ciphertext byte (after nonce)
    if blob.len() > 20 {
        blob[20] ^= 0xFF;
    }
    box_.open(&blob, b"a").is_err()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flipped_byte_rejected() {
        assert!(tamper_is_rejected(b"payload"));
    }
}
