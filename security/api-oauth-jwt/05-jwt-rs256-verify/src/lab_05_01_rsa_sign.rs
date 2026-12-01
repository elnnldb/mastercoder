//! Lab 05-01 — Generate RSA PEM and sign RS256 JWT
//! Failure modes: keygen-fail · empty-sub · sign-fail · empty-pem

use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use openssl::rsa::Rsa;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct RsaPemPair {
    pub private_pem: String,
    pub public_pem: String,
}

pub fn generate_rsa_pem(bits: u32) -> Result<RsaPemPair, &'static str> {
    if bits < 2048 {
        return Err("weak-key");
    }
    let rsa = Rsa::generate(bits).map_err(|_| "keygen-fail")?;
    let private_pem = String::from_utf8(rsa.private_key_to_pem().map_err(|_| "pem-priv-fail")?)
        .map_err(|_| "pem-utf8")?;
    let public_pem = String::from_utf8(rsa.public_key_to_pem().map_err(|_| "pem-pub-fail")?)
        .map_err(|_| "pem-utf8")?;
    if private_pem.is_empty() || public_pem.is_empty() {
        return Err("empty-pem");
    }
    Ok(RsaPemPair {
        private_pem,
        public_pem,
    })
}

pub fn sign_rs256(private_pem: &str, claims: &Claims) -> Result<String, &'static str> {
    if private_pem.trim().is_empty() {
        return Err("empty-pem");
    }
    if claims.sub.trim().is_empty() {
        return Err("empty-sub");
    }
    let key = EncodingKey::from_rsa_pem(private_pem.as_bytes()).map_err(|_| "bad-priv-pem")?;
    let header = Header::new(Algorithm::RS256);
    encode(&header, claims, &key).map_err(|_| "sign-fail")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_and_signs() {
        let pair = generate_rsa_pem(2048).unwrap();
        assert!(pair.private_pem.contains("PRIVATE KEY"));
        assert!(pair.public_pem.contains("PUBLIC KEY"));
        let tok = sign_rs256(
            &pair.private_pem,
            &Claims {
                sub: "svc-a".into(),
                exp: 9_999_999_999,
            },
        )
        .unwrap();
        assert_eq!(tok.split('.').count(), 3);
    }

    #[test]
    fn rejects_weak_and_empty() {
        assert_eq!(generate_rsa_pem(1024).err(), Some("weak-key"));
        assert_eq!(
            sign_rs256(
                "",
                &Claims {
                    sub: "x".into(),
                    exp: 1
                }
            ),
            Err("empty-pem")
        );
        let pair = generate_rsa_pem(2048).unwrap();
        assert_eq!(
            sign_rs256(
                &pair.private_pem,
                &Claims {
                    sub: "".into(),
                    exp: 1
                }
            ),
            Err("empty-sub")
        );
    }
}
