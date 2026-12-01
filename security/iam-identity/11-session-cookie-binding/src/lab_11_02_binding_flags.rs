//! Lab 11-02 — Cookie binding flags sketch
//!
//! **WHY:** Missing Secure/HttpOnly/SameSite bindings weaken session cookies.
//! **WORKED EXAMPLE:** CookieFlags must all be set for accept.
//! **HARD MODE:** Wipe; rebuild flags_ok.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CookieFlags {
    pub secure: bool,
    pub http_only: bool,
    pub same_site_strict_or_lax: bool,
}

pub fn flags_ok(f: &CookieFlags) -> Result<(), &'static str> {
    if !f.secure {
        return Err("secure_required");
    }
    if !f.http_only {
        return Err("http_only_required");
    }
    if !f.same_site_strict_or_lax {
        return Err("same_site_required");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_flags_required() {
        assert!(flags_ok(&CookieFlags {
            secure: true,
            http_only: true,
            same_site_strict_or_lax: true,
        })
        .is_ok());
        assert!(flags_ok(&CookieFlags {
            secure: false,
            http_only: true,
            same_site_strict_or_lax: true,
        })
        .is_err());
    }
}
