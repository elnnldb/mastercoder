//! Lab 09-02 — Session cookie hygiene checklist
//!
//! **WHY:** Session configuration fixtures should meet defensive cookie/session properties.
//! **WORKED EXAMPLE:** rotate on login, idle timeout, absolute lifetime caps.
//! **HARD MODE:** Wipe; rebuild session hygiene checklist.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPolicyFixture {
    pub rotate_on_login: bool,
    pub idle_timeout_secs: u64,
    pub absolute_lifetime_secs: u64,
    pub bind_to_user_agent_hash: bool,
}

pub fn session_hygiene_issues(p: &SessionPolicyFixture) -> Vec<&'static str> {
    let mut issues = Vec::new();
    if !p.rotate_on_login {
        issues.push("must rotate session id on login");
    }
    if p.idle_timeout_secs == 0 || p.idle_timeout_secs > 8 * 3600 {
        issues.push("idle timeout out of policy range");
    }
    if p.absolute_lifetime_secs == 0 || p.absolute_lifetime_secs > 24 * 3600 {
        issues.push("absolute lifetime out of policy range");
    }
    if !p.bind_to_user_agent_hash {
        issues.push("recommend UA binding for high-risk apps");
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_policy() {
        let p = SessionPolicyFixture {
            rotate_on_login: true,
            idle_timeout_secs: 1800,
            absolute_lifetime_secs: 8 * 3600,
            bind_to_user_agent_hash: true,
        };
        assert!(session_hygiene_issues(&p).is_empty());
    }

    #[test]
    fn weak_policy() {
        let p = SessionPolicyFixture {
            rotate_on_login: false,
            idle_timeout_secs: 0,
            absolute_lifetime_secs: 7 * 24 * 3600,
            bind_to_user_agent_hash: false,
        };
        assert!(session_hygiene_issues(&p).len() >= 3);
    }
}
