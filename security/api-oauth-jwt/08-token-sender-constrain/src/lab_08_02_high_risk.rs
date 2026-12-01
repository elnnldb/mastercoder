//! Lab 08-02 — Reject unconstrained tokens for high-risk scopes
//! Failure modes: unconstrained-high-risk · empty-scope · unknown-scope · mixed-scope-deny

use crate::lab_08_01_classify::{
    constraint_level, parse_presentation, ConstraintLevel, Presentation,
};

const HIGH_RISK: &[&str] = &[
    "payments:write",
    "accounts:transfer",
    "admin:impersonate",
    "keys:rotate",
];

const LOW_RISK: &[&str] = &["profile:read", "openid", "email"];

pub fn is_high_risk_scope(scope: &str) -> Result<bool, &'static str> {
    if scope.trim().is_empty() {
        return Err("empty-scope");
    }
    if HIGH_RISK.contains(&scope) {
        return Ok(true);
    }
    if LOW_RISK.contains(&scope) {
        return Ok(false);
    }
    Err("unknown-scope")
}

pub fn scopes_require_constraint(scopes: &[&str]) -> Result<bool, &'static str> {
    if scopes.is_empty() {
        return Err("empty-scope");
    }
    let mut need = false;
    for s in scopes {
        if is_high_risk_scope(s)? {
            need = true;
        }
    }
    Ok(need)
}

pub fn enforce_sender_constraint(
    presentation: Presentation,
    scopes: &[&str],
) -> Result<(), &'static str> {
    let need = scopes_require_constraint(scopes)?;
    let level = constraint_level(presentation);
    if need && level == ConstraintLevel::None {
        return Err("unconstrained-high-risk");
    }
    Ok(())
}

pub fn enforce_from_labels(
    presentation_label: &str,
    scopes: &[&str],
) -> Result<(), &'static str> {
    let p = parse_presentation(presentation_label)?;
    enforce_sender_constraint(p, scopes)
}

/// Mixed batch: if any high-risk present with bearer, deny whole request.
pub fn gate_token_request(
    presentation_label: &str,
    scopes: &[&str],
    has_dpop: bool,
    has_mtls: bool,
) -> Result<(), &'static str> {
    let p = parse_presentation(presentation_label)?;
    match p {
        Presentation::DpopConstrained if !has_dpop => return Err("missing-proof"),
        Presentation::MtlsConstrained if !has_mtls => return Err("missing-cert"),
        _ => {}
    }
    enforce_sender_constraint(p, scopes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_bearer_low_risk() {
        assert!(enforce_from_labels("bearer", &["profile:read"]).is_ok());
        assert!(enforce_from_labels("dpop", &["payments:write"]).is_ok());
        assert!(enforce_from_labels("mtls", &["accounts:transfer"]).is_ok());
    }

    #[test]
    fn rejects_bearer_high_risk() {
        assert_eq!(
            enforce_from_labels("bearer", &["payments:write"]),
            Err("unconstrained-high-risk")
        );
        assert_eq!(
            enforce_from_labels("bearer", &["profile:read", "keys:rotate"]),
            Err("unconstrained-high-risk")
        );
    }

    #[test]
    fn gate_and_unknown() {
        assert_eq!(is_high_risk_scope(""), Err("empty-scope"));
        assert_eq!(is_high_risk_scope("weird"), Err("unknown-scope"));
        assert_eq!(
            gate_token_request("dpop", &["payments:write"], false, false),
            Err("missing-proof")
        );
        assert!(gate_token_request("dpop", &["payments:write"], true, false).is_ok());
    }
}
