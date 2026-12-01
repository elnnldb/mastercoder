//! Lab 02-01 — Pushed Authorization Request field catalog (fail-closed)
//! Failure modes: missing-client-id · missing-redirect · missing-challenge · unknown-field · empty-value

use std::collections::BTreeMap;

/// Allowlisted PAR request body fields (teaching façade).
pub const PAR_ALLOWED: &[&str] = &[
    "client_id",
    "redirect_uri",
    "response_type",
    "scope",
    "state",
    "code_challenge",
    "code_challenge_method",
    "nonce",
];

pub const PAR_REQUIRED: &[&str] = &[
    "client_id",
    "redirect_uri",
    "response_type",
    "code_challenge",
    "code_challenge_method",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParRequest {
    pub fields: BTreeMap<String, String>,
}

pub fn parse_par(pairs: &[(&str, &str)]) -> Result<ParRequest, &'static str> {
    if pairs.is_empty() {
        return Err("empty-par");
    }
    let mut fields = BTreeMap::new();
    for (k, v) in pairs {
        if k.is_empty() {
            return Err("empty-key");
        }
        if !PAR_ALLOWED.contains(k) {
            return Err("unknown-field");
        }
        if v.trim().is_empty() {
            return Err("empty-value");
        }
        if fields.insert((*k).to_string(), (*v).to_string()).is_some() {
            return Err("duplicate-field");
        }
    }
    for req in PAR_REQUIRED {
        if !fields.contains_key(*req) {
            return match *req {
                "client_id" => Err("missing-client-id"),
                "redirect_uri" => Err("missing-redirect"),
                "code_challenge" => Err("missing-challenge"),
                "code_challenge_method" => Err("missing-challenge-method"),
                "response_type" => Err("missing-response-type"),
                _ => Err("missing-required"),
            };
        }
    }
    if fields.get("code_challenge_method").map(String::as_str) != Some("S256") {
        return Err("challenge-method-not-s256");
    }
    if fields.get("response_type").map(String::as_str) != Some("code") {
        return Err("response-type-not-code");
    }
    Ok(ParRequest { fields })
}

pub fn request_uri_sketch(client_id: &str, nonce: u64) -> Result<String, &'static str> {
    if client_id.is_empty() {
        return Err("empty-client-id");
    }
    Ok(format!("urn:ietf:params:oauth:request_uri:par-{client_id}-{nonce}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_pairs() -> Vec<(&'static str, &'static str)> {
        vec![
            ("client_id", "app-1"),
            ("redirect_uri", "https://app.example/cb"),
            ("response_type", "code"),
            ("code_challenge", "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"),
            ("code_challenge_method", "S256"),
            ("scope", "openid"),
        ]
    }

    #[test]
    fn accepts_valid_par() {
        let par = parse_par(&valid_pairs()).unwrap();
        assert_eq!(par.fields.get("client_id").unwrap(), "app-1");
        let uri = request_uri_sketch("app-1", 7).unwrap();
        assert!(uri.contains("app-1"));
    }

    #[test]
    fn rejects_unknown_and_missing() {
        let mut bad = valid_pairs();
        bad.push(("evil_param", "1"));
        assert_eq!(parse_par(&bad), Err("unknown-field"));

        let missing: Vec<_> = valid_pairs()
            .into_iter()
            .filter(|(k, _)| *k != "client_id")
            .collect();
        assert_eq!(parse_par(&missing), Err("missing-client-id"));
    }

    #[test]
    fn rejects_plain_method_and_empty() {
        let mut plain = valid_pairs();
        for (k, v) in plain.iter_mut() {
            if *k == "code_challenge_method" {
                *v = "plain";
            }
        }
        assert_eq!(parse_par(&plain), Err("challenge-method-not-s256"));
        assert_eq!(parse_par(&[]), Err("empty-par"));
        assert_eq!(request_uri_sketch("", 1), Err("empty-client-id"));
    }
}
