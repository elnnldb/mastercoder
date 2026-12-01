//! Lab 08-02 — Assertion (authentication) ceremony fields
//!
//! **WHY:** Authn assertions must echo challenge and present a known credential id.
//! **WORKED EXAMPLE:** AssertionResponse completeness + challenge bind.
//! **HARD MODE:** Wipe; rebuild assertion_fields_ok.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssertionRequest {
    pub challenge: String,
    pub rp_id: String,
    pub allow_credential_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssertionResponse {
    pub challenge_echo: String,
    pub rp_id: String,
    pub credential_id: String,
    pub signature_handle: String,
    pub sign_count: u32,
}

pub fn assertion_fields_ok(req: &AssertionRequest, resp: &AssertionResponse) -> Result<(), &'static str> {
    if req.challenge.trim().is_empty() {
        return Err("empty_challenge");
    }
    if resp.signature_handle.trim().is_empty() {
        return Err("empty_signature");
    }
    if resp.challenge_echo != req.challenge {
        return Err("challenge_mismatch");
    }
    if resp.rp_id != req.rp_id {
        return Err("rp_id_mismatch");
    }
    if !req
        .allow_credential_ids
        .iter()
        .any(|id| id == &resp.credential_id)
    {
        return Err("credential_not_allowed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_allowed_assertion() {
        let req = AssertionRequest {
            challenge: "c9".into(),
            rp_id: "example.com".into(),
            allow_credential_ids: vec!["cred-1".into(), "cred-2".into()],
        };
        let resp = AssertionResponse {
            challenge_echo: "c9".into(),
            rp_id: "example.com".into(),
            credential_id: "cred-2".into(),
            signature_handle: "sig".into(),
            sign_count: 3,
        };
        assert!(assertion_fields_ok(&req, &resp).is_ok());
    }

    #[test]
    fn rejects_unknown_cred() {
        let req = AssertionRequest {
            challenge: "c9".into(),
            rp_id: "example.com".into(),
            allow_credential_ids: vec!["cred-1".into()],
        };
        let resp = AssertionResponse {
            challenge_echo: "c9".into(),
            rp_id: "example.com".into(),
            credential_id: "cred-x".into(),
            signature_handle: "sig".into(),
            sign_count: 1,
        };
        assert!(assertion_fields_ok(&req, &resp).is_err());
    }
}
