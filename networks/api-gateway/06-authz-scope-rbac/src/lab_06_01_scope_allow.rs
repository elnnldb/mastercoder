//! Lab 06-01 — OAuth-style scope allow
//!
//! **WHY:** Routes declare required scopes; token must present them.
//! **WORKED EXAMPLE:** Intersection check.
//! **HARD MODE:** Wipe; rebuild scope gate.

pub fn has_all_scopes(have: &[&str], need: &[&str]) -> bool {
    need.iter().all(|n| have.contains(n))
}

pub fn scope_allow(have: &[&str], need: &[&str]) -> Result<(), &'static str> {
    if has_all_scopes(have, need) {
        Ok(())
    } else {
        Err("insufficient_scope")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_all() {
        assert!(scope_allow(&["read", "write"], &["read"]).is_ok());
        assert!(scope_allow(&["read"], &["read", "write"]).is_err());
    }
}
