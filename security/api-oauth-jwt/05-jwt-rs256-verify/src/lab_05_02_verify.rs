//! Lab 05-02 — RS256 verify; reject wrong public key
//! Failure modes: wrong-key · empty-token · empty-pem · alg-not-rs256 · verify-fail

use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};

use crate::lab_05_01_rsa_sign::{generate_rsa_pem, sign_rs256, Claims};

pub fn verify_rs256(public_pem: &str, token: &str) -> Result<Claims, &'static str> {
    if public_pem.trim().is_empty() {
        return Err("empty-pem");
    }
    if token.trim().is_empty() {
        return Err("empty-token");
    }
    let key = DecodingKey::from_rsa_pem(public_pem.as_bytes()).map_err(|_| "bad-pub-pem")?;
    let mut validation = Validation::new(Algorithm::RS256);
    validation.validate_exp = false;
    validation.algorithms = vec![Algorithm::RS256];
    let data = decode::<Claims>(token, &key, &validation).map_err(|_| "verify-fail")?;
    if data.header.alg != Algorithm::RS256 {
        return Err("alg-not-rs256");
    }
    if data.claims.sub.trim().is_empty() {
        return Err("empty-sub");
    }
    Ok(data.claims)
}

pub fn verify_or_wrong_key(public_pem: &str, token: &str) -> Result<Claims, &'static str> {
    match verify_rs256(public_pem, token) {
        Ok(c) => Ok(c),
        Err("verify-fail") => Err("wrong-key"),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_matching_key() {
        let pair = generate_rsa_pem(2048).unwrap();
        let claims = Claims {
            sub: "svc-a".into(),
            exp: 9_999_999_999,
        };
        let tok = sign_rs256(&pair.private_pem, &claims).unwrap();
        let got = verify_rs256(&pair.public_pem, &tok).unwrap();
        assert_eq!(got, claims);
    }

    #[test]
    fn rejects_wrong_key() {
        let a = generate_rsa_pem(2048).unwrap();
        let b = generate_rsa_pem(2048).unwrap();
        let tok = sign_rs256(
            &a.private_pem,
            &Claims {
                sub: "svc-a".into(),
                exp: 9_999_999_999,
            },
        )
        .unwrap();
        assert_eq!(
            verify_or_wrong_key(&b.public_pem, &tok),
            Err("wrong-key")
        );
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(verify_rs256("", "a.b.c"), Err("empty-pem"));
        let pair = generate_rsa_pem(2048).unwrap();
        assert_eq!(verify_rs256(&pair.public_pem, ""), Err("empty-token"));
    }
}
