//! Lab 03-01 — Issue short-lived credential
//!
//! **WHY:** Dynamic creds reduce standing privilege vs long-lived static secrets.
//! **WORKED EXAMPLE:** issue returns Cred with ttl; valid only before expiry.
//! **HARD MODE:** Wipe; rebuild Issuer from Cred fields alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cred {
    pub id: String,
    pub username: String,
    pub issued_at: u64,
    pub ttl_secs: u64,
    pub revoked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueError {
    EmptyRole,
    ZeroTtl,
}

pub fn issue(role: &str, now: u64, ttl_secs: u64) -> Result<Cred, IssueError> {
    if role.trim().is_empty() {
        return Err(IssueError::EmptyRole);
    }
    if ttl_secs == 0 {
        return Err(IssueError::ZeroTtl);
    }
    Ok(Cred {
        id: format!("cred-{role}-{now}"),
        username: format!("{role}-dyn"),
        issued_at: now,
        ttl_secs,
        revoked: false,
    })
}

pub fn is_usable(c: &Cred, now: u64) -> bool {
    !c.revoked && now < c.issued_at.saturating_add(c.ttl_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issues_usable_cred() {
        let c = issue("db-ro", 100, 30).unwrap();
        assert!(is_usable(&c, 120));
        assert!(!is_usable(&c, 130));
    }

    #[test]
    fn rejects_empty_role() {
        assert_eq!(issue("", 1, 10), Err(IssueError::EmptyRole));
    }
}
