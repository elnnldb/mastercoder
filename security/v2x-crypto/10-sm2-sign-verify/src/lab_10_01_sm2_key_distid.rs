//! Lab 10-01 — SM2 key + DistId binding
//! Failure modes: empty-distid · key-fail

use rand_core::OsRng;
use sm2::dsa::SigningKey;
use sm2::SecretKey;

pub fn require_distid(distid: &str) -> Result<(), &'static str> {
    if distid.is_empty() {
        Err("empty-distid")
    } else {
        Ok(())
    }
}

pub fn sm2_signing_key(distid: &str) -> Result<SigningKey, &'static str> {
    require_distid(distid)?;
    let sk = SecretKey::random(&mut OsRng);
    SigningKey::new(distid, &sk).map_err(|_| "key-fail")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distid_required() {
        assert_eq!(require_distid(""), Err("empty-distid"));
        assert!(sm2_signing_key("1234567812345678").is_ok());
    }
}
