//! Lab 12-01 — decrypt∘encrypt property
//!
//! **WHY:** Crypto bugs hide in edge cases. Property tests: open(seal(m)) == m.
//!
//! **WORKED EXAMPLE:** oracle over teaching AEAD (**NOT FOR PROD**).
//!
//! **HARD MODE:** blank and rebuild in 48h.

use m05_aead::lab_05_01_aead_interface::Aead;
use m05_aead::lab_05_02_teaching_hmac_xor::TeachingHmacXorAead;

pub fn roundtrip_property(msg: &[u8], aad: &[u8]) -> bool {
    let box_ = TeachingHmacXorAead::new([b'p'; 32]).expect("key");
    match box_.seal(msg, aad, None).and_then(|blob| box_.open(&blob, aad)) {
        Ok(out) => out == msg,
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_payload() {
        assert!(roundtrip_property(b"", b""));
        assert!(roundtrip_property(b"hello", b"aad"));
        assert!(roundtrip_property(&[0u8; 64], b"x"));
    }
}
