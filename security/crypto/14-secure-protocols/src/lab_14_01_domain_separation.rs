//! Lab 14-01 — domain separation
//!
//! **WHY:** Same key used in two protocols can enable cross-protocol attacks.
//! Prefix labels into MAC/KDF inputs.
//!
//! **WORKED EXAMPLE:** mac(key, label || msg) differs across labels.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::hmac;

pub fn domain_mac(key: &[u8], domain: &str, msg: &[u8]) -> Vec<u8> {
    let mac_key = hmac::Key::new(hmac::HMAC_SHA256, key);
    let mut input = domain.as_bytes().to_vec();
    input.push(0);
    input.extend_from_slice(msg);
    hmac::sign(&mac_key, &input).as_ref().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domains_differ() {
        let a = domain_mac(b"k", "login", b"user");
        let b = domain_mac(b"k", "reset", b"user");
        assert_ne!(a, b);
        assert_eq!(a, domain_mac(b"k", "login", b"user"));
    }
}
