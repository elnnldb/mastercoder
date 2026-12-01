//! Lab 10-02 — revoke + dual verify helper
//!
//! **WHY:** After grace period, drop previous. Verification tries keys until one works.
//!
//! **WORKED EXAMPLE:** HMAC verify across keyring.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use crate::lab_10_01_rotation_window::Keyring;
use subtle::ConstantTimeEq;
use ring::hmac;

pub fn mac(key: &[u8], msg: &[u8]) -> Vec<u8> {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    hmac::sign(&key, msg).as_ref().to_vec()
}

pub fn verify_with_keyring(kr: &Keyring, msg: &[u8], tag: &[u8]) -> bool {
    for k in kr.verify_keys() {
        let expected = mac(k, msg);
        if expected.len() == tag.len() && bool::from(expected.ct_eq(tag)) {
            return true;
        }
    }
    false
}

pub fn revoke_previous(kr: &mut Keyring) {
    kr.previous = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_verify_then_revoke() {
        let mut kr = Keyring::new(b"k1".to_vec());
        let tag_old = mac(kr.seal_key(), b"msg");
        kr.rotate(b"k2".to_vec());
        assert!(verify_with_keyring(&kr, b"msg", &tag_old));
        let tag_new = mac(kr.seal_key(), b"msg");
        assert!(verify_with_keyring(&kr, b"msg", &tag_new));
        revoke_previous(&mut kr);
        assert!(!verify_with_keyring(&kr, b"msg", &tag_old));
        assert!(verify_with_keyring(&kr, b"msg", &tag_new));
    }
}
