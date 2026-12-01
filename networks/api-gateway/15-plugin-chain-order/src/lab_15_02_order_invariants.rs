//! Lab 15-02 — Auth before rate-limit invariant
//!
//! **WHY:** Rate-limiting unauthenticated traffic may still be desired, but
//! authz must never run before authn; document/check invariants.
//! **WORKED EXAMPLE:** Validate required ordering constraints.
//! **HARD MODE:** Wipe; rebuild invariant checker.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Authn,
    Authz,
    RateLimit,
    Transform,
    Upstream,
}

pub fn check_invariants(stages: &[Stage]) -> Result<(), &'static str> {
    let pos = |s: Stage| stages.iter().position(|x| *x == s);
    let authn = pos(Stage::Authn).ok_or("missing authn")?;
    let authz = pos(Stage::Authz).ok_or("missing authz")?;
    let upstream = pos(Stage::Upstream).ok_or("missing upstream")?;
    if authn >= authz {
        return Err("authn must precede authz");
    }
    if authz >= upstream {
        return Err("authz must precede upstream");
    }
    if let Some(rl) = pos(Stage::RateLimit) {
        if rl >= upstream {
            return Err("rate limit must precede upstream");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_chain() {
        let ok = [
            Stage::Authn,
            Stage::Authz,
            Stage::RateLimit,
            Stage::Transform,
            Stage::Upstream,
        ];
        assert!(check_invariants(&ok).is_ok());
    }

    #[test]
    fn rejects_authz_before_authn() {
        let bad = [Stage::Authz, Stage::Authn, Stage::Upstream];
        assert!(check_invariants(&bad).is_err());
    }
}
