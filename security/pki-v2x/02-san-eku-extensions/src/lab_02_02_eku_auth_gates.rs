//! Lab 02-02 — EKU serverAuth / clientAuth gates
//!
//! **WHY:** Wrong EKU → wrong role (e.g. client cert used as server).
//! **WORKED EXAMPLE:** Require serverAuth for TLS server profile.
//! **HARD MODE:** Wipe; rebuild Eku + require_eku alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eku {
    ServerAuth,
    ClientAuth,
    CodeSigning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EkuError {
    Missing,
}

pub fn require_eku(present: &[Eku], needed: Eku) -> Result<(), EkuError> {
    if present.contains(&needed) {
        Ok(())
    } else {
        Err(EkuError::Missing)
    }
}

pub fn is_tls_server_profile(present: &[Eku]) -> bool {
    require_eku(present, Eku::ServerAuth).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_auth_ok() {
        assert!(require_eku(&[Eku::ServerAuth, Eku::ClientAuth], Eku::ServerAuth).is_ok());
        assert!(is_tls_server_profile(&[Eku::ServerAuth]));
    }

    #[test]
    fn client_only_not_server() {
        assert_eq!(
            require_eku(&[Eku::ClientAuth], Eku::ServerAuth),
            Err(EkuError::Missing)
        );
        assert!(!is_tls_server_profile(&[Eku::ClientAuth]));
    }
}
