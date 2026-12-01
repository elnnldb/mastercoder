//! Adversarial API OAuth / JWT / mTLS / OWASP gates (defensive).

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use sha2::{Digest, Sha256};

/// Reject tokens whose unprotected header claims `alg=none`.
pub fn reject_alg_none(token: &str) -> Result<(), &'static str> {
    if token.trim().is_empty() {
        return Err("empty-token");
    }
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 {
        return Err("not-jwt-shaped");
    }
    let raw = URL_SAFE_NO_PAD
        .decode(parts[0])
        .map_err(|_| "bad-header-b64")?;
    let v: serde_json::Value = serde_json::from_slice(&raw).map_err(|_| "bad-header-json")?;
    let alg = v
        .get("alg")
        .and_then(|a| a.as_str())
        .ok_or("missing-alg")?;
    match alg {
        "none" | "None" | "NONE" => Err("alg-none"),
        "HS256" | "RS256" | "ES256" => Ok(()),
        _ => Err("alg-denied"),
    }
}

pub fn forge_alg_none(payload_json: &str) -> String {
    let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"none","typ":"JWT"}"#);
    let payload = URL_SAFE_NO_PAD.encode(payload_json.as_bytes());
    format!("{header}.{payload}.")
}

pub fn s256_challenge(verifier: &str) -> Result<String, &'static str> {
    if verifier.is_empty() {
        return Err("empty-verifier");
    }
    Ok(URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())))
}

pub fn reject_pkce_mismatch(
    verifier: &str,
    challenge: &str,
    method: &str,
) -> Result<(), &'static str> {
    if verifier.is_empty() {
        return Err("empty-verifier");
    }
    if challenge.is_empty() {
        return Err("empty-challenge");
    }
    if method == "plain" {
        return Err("plain-when-s256");
    }
    if method != "S256" {
        return Err("unknown-method");
    }
    let expected = s256_challenge(verifier)?;
    if expected != challenge {
        return Err("pkce-mismatch");
    }
    Ok(())
}

pub fn reject_dpop_htu_mismatch(proof_htu: &str, request_url: &str) -> Result<(), &'static str> {
    if proof_htu.is_empty() || request_url.is_empty() {
        return Err("empty-htu");
    }
    if proof_htu != request_url {
        return Err("htu-mismatch");
    }
    Ok(())
}

pub fn reject_bola(subject: &str, object_owner: &str, object_id: &str) -> Result<(), &'static str> {
    if object_id.is_empty() {
        return Err("empty-object");
    }
    if subject != object_owner {
        return Err("bola-object-mismatch");
    }
    Ok(())
}

pub fn reject_mtls_san_mismatch(expected_san: &str, presented_san: &str) -> Result<(), &'static str> {
    if expected_san.is_empty() || presented_san.is_empty() {
        return Err("empty-san");
    }
    if expected_san != presented_san {
        return Err("san-mismatch");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alg_none_rejected() {
        let forged = forge_alg_none(r#"{"sub":"admin"}"#);
        assert_eq!(reject_alg_none(&forged), Err("alg-none"));
        let ok_header = URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256","typ":"JWT"}"#);
        let tok = format!("{ok_header}.e30.");
        assert!(reject_alg_none(&tok).is_ok());
    }

    #[test]
    fn pkce_mismatch_rejected() {
        let v = "a".repeat(43);
        let ch = s256_challenge(&v).unwrap();
        assert!(reject_pkce_mismatch(&v, &ch, "S256").is_ok());
        assert_eq!(
            reject_pkce_mismatch(&v, "wrong", "S256"),
            Err("pkce-mismatch")
        );
        assert_eq!(
            reject_pkce_mismatch(&v, &v, "plain"),
            Err("plain-when-s256")
        );
    }

    #[test]
    fn dpop_bola_mtls() {
        assert_eq!(
            reject_dpop_htu_mismatch("https://rs/a", "https://rs/b"),
            Err("htu-mismatch")
        );
        assert!(reject_dpop_htu_mismatch("https://rs/a", "https://rs/a").is_ok());
        assert_eq!(
            reject_bola("u1", "u2", "obj"),
            Err("bola-object-mismatch")
        );
        assert!(reject_bola("u1", "u1", "obj").is_ok());
        assert_eq!(
            reject_mtls_san_mismatch("app.example", "evil.example"),
            Err("san-mismatch")
        );
        assert!(reject_mtls_san_mismatch("app.example", "app.example").is_ok());
    }
}
