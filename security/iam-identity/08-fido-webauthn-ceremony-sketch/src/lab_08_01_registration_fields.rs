//! Lab 08-01 — Registration (attestation) ceremony fields
//!
//! **WHY:** Servers must bind challenge + rpId before accepting a new credential.
//! **WORKED EXAMPLE:** RegistrationRequest / AttestationResponse field completeness gate.
//! **HARD MODE:** Wipe; rebuild structs + completeness check.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistrationRequest {
    pub challenge: String,
    pub rp_id: String,
    pub user_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttestationResponse {
    pub challenge_echo: String,
    pub rp_id: String,
    pub credential_id: String,
    pub public_key_handle: String,
}

pub fn registration_fields_ok(req: &RegistrationRequest, resp: &AttestationResponse) -> Result<(), &'static str> {
    if req.challenge.trim().is_empty() || req.rp_id.trim().is_empty() || req.user_id.trim().is_empty() {
        return Err("incomplete_request");
    }
    if resp.credential_id.trim().is_empty() || resp.public_key_handle.trim().is_empty() {
        return Err("incomplete_attestation");
    }
    if resp.challenge_echo != req.challenge {
        return Err("challenge_mismatch");
    }
    if resp.rp_id != req.rp_id {
        return Err("rp_id_mismatch");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_matching_registration() {
        let req = RegistrationRequest {
            challenge: "c1".into(),
            rp_id: "example.com".into(),
            user_id: "u-1".into(),
        };
        let resp = AttestationResponse {
            challenge_echo: "c1".into(),
            rp_id: "example.com".into(),
            credential_id: "cred-9".into(),
            public_key_handle: "pk-9".into(),
        };
        assert!(registration_fields_ok(&req, &resp).is_ok());
    }

    #[test]
    fn rejects_challenge_mismatch() {
        let req = RegistrationRequest {
            challenge: "c1".into(),
            rp_id: "example.com".into(),
            user_id: "u-1".into(),
        };
        let resp = AttestationResponse {
            challenge_echo: "c2".into(),
            rp_id: "example.com".into(),
            credential_id: "cred-9".into(),
            public_key_handle: "pk-9".into(),
        };
        assert!(registration_fields_ok(&req, &resp).is_err());
    }
}
