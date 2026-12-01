//! Lab 04-02 — Reject alg=none and alg confusion (HS256 allowlist only)
//! Failure modes: alg-none · alg-confusion · missing-alg · empty-token · not-three-parts

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::Value;

use crate::lab_04_01_sign_verify::{verify_hs256, Claims};

/// Inspect unprotected JWT header alg without trusting it for verification.
pub fn header_alg(token: &str) -> Result<String, &'static str> {
    if token.trim().is_empty() {
        return Err("empty-token");
    }
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err("not-three-parts");
    }
    let raw = URL_SAFE_NO_PAD
        .decode(parts[0])
        .map_err(|_| "bad-header-b64")?;
    let v: Value = serde_json::from_slice(&raw).map_err(|_| "bad-header-json")?;
    let alg = v
        .get("alg")
        .and_then(|a| a.as_str())
        .ok_or("missing-alg")?;
    Ok(alg.to_string())
}

pub fn allowlist_hs256_only(alg: &str) -> Result<(), &'static str> {
    match alg {
        "HS256" => Ok(()),
        "none" | "None" | "NONE" => Err("alg-none"),
        "RS256" | "ES256" | "PS256" | "HS384" | "HS512" => Err("alg-confusion"),
        "" => Err("missing-alg"),
        _ => Err("alg-denied"),
    }
}

/// Fail-closed verify: header must claim HS256 AND HMAC must verify.
pub fn verify_hs256_strict(secret: &[u8], token: &str) -> Result<Claims, &'static str> {
    let alg = header_alg(token)?;
    allowlist_hs256_only(&alg)?;
    verify_hs256(secret, token)
}

/// Build an unsigned `alg=none` token for negative tests (defensive teaching only).
pub fn forge_alg_none_for_test(payload_json: &str) -> Result<String, &'static str> {
    let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"none","typ":"JWT"}"#);
    let payload = URL_SAFE_NO_PAD.encode(payload_json.as_bytes());
    Ok(format!("{header}.{payload}."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_04_01_sign_verify::sign_hs256;

    #[test]
    fn accepts_hs256_header() {
        let secret = b"super-secret-hmac-key-32bytes!!";
        let claims = Claims {
            sub: "u1".into(),
            exp: 9_999_999_999,
        };
        let tok = sign_hs256(secret, &claims).unwrap();
        assert_eq!(header_alg(&tok).unwrap(), "HS256");
        assert!(verify_hs256_strict(secret, &tok).is_ok());
    }

    #[test]
    fn rejects_alg_none() {
        let forged = forge_alg_none_for_test(r#"{"sub":"admin","exp":9999999999}"#).unwrap();
        assert_eq!(header_alg(&forged).unwrap(), "none");
        assert_eq!(allowlist_hs256_only("none"), Err("alg-none"));
        assert_eq!(
            verify_hs256_strict(b"secret-aaaaaaaaaaaaaaaaaaaaaaa", &forged),
            Err("alg-none")
        );
    }

    #[test]
    fn rejects_alg_confusion_labels() {
        assert_eq!(allowlist_hs256_only("RS256"), Err("alg-confusion"));
        assert_eq!(allowlist_hs256_only("ES256"), Err("alg-confusion"));
        assert_eq!(header_alg("a.b"), Err("not-three-parts"));
        assert_eq!(header_alg(""), Err("empty-token"));
    }
}
