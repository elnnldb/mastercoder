//! Lab 02-01 — HMAC-SHA256 tag
//!
//! **WHY:** Authenticity requires a key. HMAC is the workhorse MAC.
//!
//! **WORKED EXAMPLE:** RFC 4231-style key/msg → 32-byte tag.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::hmac;

pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> Vec<u8> {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    hmac::sign(&key, msg).as_ref().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_tag() {
        let t1 = hmac_sha256(b"key", b"msg");
        let t2 = hmac_sha256(b"key", b"msg");
        assert_eq!(t1, t2);
        assert_eq!(t1.len(), 32);
    }

    #[test]
    fn different_key_differs() {
        assert_ne!(hmac_sha256(b"k1", b"m"), hmac_sha256(b"k2", b"m"));
    }
}
