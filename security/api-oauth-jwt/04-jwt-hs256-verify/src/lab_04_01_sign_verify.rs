//! Lab 04-01 — HS256 JWT sign / verify with jsonwebtoken
//! Failure modes: empty-secret · empty-sub · verify-fail · bad-token

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

pub fn sign_hs256(secret: &[u8], claims: &Claims) -> Result<String, &'static str> {
    if secret.is_empty() {
        return Err("empty-secret");
    }
    if claims.sub.trim().is_empty() {
        return Err("empty-sub");
    }
    let header = Header::new(Algorithm::HS256);
    encode(
        &header,
        claims,
        &EncodingKey::from_secret(secret),
    )
    .map_err(|_| "sign-fail")
}

pub fn verify_hs256(secret: &[u8], token: &str) -> Result<Claims, &'static str> {
    if secret.is_empty() {
        return Err("empty-secret");
    }
    if token.trim().is_empty() {
        return Err("empty-token");
    }
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = false; // teaching façade; focus on alg/HMAC
    validation.algorithms = vec![Algorithm::HS256];
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret),
        &validation,
    )
    .map_err(|_| "verify-fail")?;
    if data.claims.sub.trim().is_empty() {
        return Err("empty-sub");
    }
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let secret = b"super-secret-hmac-key-32bytes!!";
        let claims = Claims {
            sub: "user-42".into(),
            exp: 9_999_999_999,
        };
        let tok = sign_hs256(secret, &claims).unwrap();
        let got = verify_hs256(secret, &tok).unwrap();
        assert_eq!(got, claims);
    }

    #[test]
    fn rejects_wrong_secret() {
        let claims = Claims {
            sub: "user-42".into(),
            exp: 9_999_999_999,
        };
        let tok = sign_hs256(b"secret-aaaaaaaaaaaaaaaaaaaaaaa", &claims).unwrap();
        assert_eq!(
            verify_hs256(b"secret-bbbbbbbbbbbbbbbbbbbbbbb", &tok),
            Err("verify-fail")
        );
    }

    #[test]
    fn rejects_empty() {
        let claims = Claims {
            sub: "".into(),
            exp: 1,
        };
        assert_eq!(sign_hs256(b"secret", &claims), Err("empty-sub"));
        assert_eq!(
            sign_hs256(b"", &Claims {
                sub: "x".into(),
                exp: 1
            }),
            Err("empty-secret")
        );
        assert_eq!(verify_hs256(b"secret", ""), Err("empty-token"));
    }
}
