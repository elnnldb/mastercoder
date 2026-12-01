//! Lab 02-02 — constant-time verify gate
//!
//! **WHY:** `==` on digests can leak timing. Always verify MACs in constant time.
//!
//! **WORKED EXAMPLE:** accept only when tag matches; reject wrong length safely.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::hmac;

pub fn verify_hmac(key: &[u8], msg: &[u8], tag: &[u8]) -> bool {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    // `hmac::verify` is the correct constant-time API for ring tags.
    hmac::verify(&key, msg, tag).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::hmac;

    #[test]
    fn accepts_good_tag() {
        let key = hmac::Key::new(hmac::HMAC_SHA256, b"secret");
        let tag = hmac::sign(&key, b"hello");
        assert!(verify_hmac(b"secret", b"hello", tag.as_ref()));
    }

    #[test]
    fn rejects_bad_tag() {
        assert!(!verify_hmac(b"secret", b"hello", &[0u8; 32]));
    }

    #[test]
    fn rejects_wrong_length() {
        assert!(!verify_hmac(b"secret", b"hello", b"short"));
    }
}
