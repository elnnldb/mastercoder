//! Lab 15-01 — keyUsage + EKU gate
//!
//! **WHY:** Profile validation combines key usage bits with EKU.
//! **WORKED EXAMPLE:** TLS server profile needs digitalSignature + serverAuth.
//! **HARD MODE:** Wipe; rebuild Profile + profile_ok alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyUsage {
    pub digital_signature: bool,
    pub key_encipherment: bool,
    pub key_cert_sign: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eku {
    ServerAuth,
    ClientAuth,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    KeyUsage,
    Eku,
}

pub fn tls_server_ok(ku: KeyUsage, eku: &[Eku]) -> Result<(), ProfileError> {
    if !ku.digital_signature {
        return Err(ProfileError::KeyUsage);
    }
    if !eku.contains(&Eku::ServerAuth) {
        return Err(ProfileError::Eku);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_profile_ok() {
        let ku = KeyUsage {
            digital_signature: true,
            key_encipherment: true,
            key_cert_sign: false,
        };
        assert!(tls_server_ok(ku, &[Eku::ServerAuth]).is_ok());
    }

    #[test]
    fn missing_eku() {
        let ku = KeyUsage {
            digital_signature: true,
            key_encipherment: false,
            key_cert_sign: false,
        };
        assert_eq!(tls_server_ok(ku, &[Eku::ClientAuth]), Err(ProfileError::Eku));
    }
}
