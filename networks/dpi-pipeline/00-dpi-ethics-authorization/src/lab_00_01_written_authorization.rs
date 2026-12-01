//! Lab 00-01 — Written authorization record gate
//!
//! **WHY:** DPI without written authorization is out of scope for this track.
//! **WORKED EXAMPLE:** Require owner, scope, and expiry fields.
//! **HARD MODE:** Wipe; rebuild `authorization_valid`.
//! AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenAuth {
    pub owner: String,
    pub scope: String,
    pub expires_epoch: u64,
    pub signed_off: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthError {
    MissingOwner,
    MissingScope,
    NotSignedOff,
    Expired,
}

pub fn authorization_valid(auth: &WrittenAuth, now_epoch: u64) -> Result<(), AuthError> {
    if auth.owner.trim().is_empty() {
        return Err(AuthError::MissingOwner);
    }
    if auth.scope.trim().is_empty() {
        return Err(AuthError::MissingScope);
    }
    if !auth.signed_off {
        return Err(AuthError::NotSignedOff);
    }
    if now_epoch > auth.expires_epoch {
        return Err(AuthError::Expired);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> WrittenAuth {
        WrittenAuth {
            owner: "lab-net-ops".into(),
            scope: "10.0.0.0/8 lab vlan".into(),
            expires_epoch: 2_000_000_000,
            signed_off: true,
        }
    }

    #[test]
    fn accepts_complete_auth() {
        assert_eq!(authorization_valid(&good(), 1_700_000_000), Ok(()));
    }

    #[test]
    fn rejects_incomplete_or_expired() {
        let mut a = good();
        a.owner.clear();
        assert_eq!(authorization_valid(&a, 1_700_000_000), Err(AuthError::MissingOwner));
        let mut b = good();
        b.signed_off = false;
        assert_eq!(authorization_valid(&b, 1_700_000_000), Err(AuthError::NotSignedOff));
        assert_eq!(authorization_valid(&good(), 2_100_000_000), Err(AuthError::Expired));
    }
}
