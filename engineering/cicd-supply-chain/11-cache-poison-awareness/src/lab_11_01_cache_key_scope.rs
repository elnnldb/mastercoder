//! Lab 11-01 — cache key scope
//!
//! **WHY:** Cache keys must be scoped to prevent cross-repo poison.
//! **WORKED EXAMPLE:** Build key from repo + branch + lockfile hash.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheKey {
    pub repo: String,
    pub branch: String,
    pub lock_hash: String,
}

pub fn format_key(k: &CacheKey) -> String {
    format!("{}|{}|{}", k.repo, k.branch, k.lock_hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scoped_key() {
        let k = CacheKey {
            repo: "org/app".into(),
            branch: "main".into(),
            lock_hash: "abc".into(),
        };
        assert_eq!(format_key(&k), "org/app|main|abc");
    }
}

