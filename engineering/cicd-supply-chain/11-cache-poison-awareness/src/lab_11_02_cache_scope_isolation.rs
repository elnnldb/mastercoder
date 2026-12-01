//! Lab 11-02 — cache scope isolation
//!
//! **WHY:** Jobs from another repo must not hit this cache key.
//! **WORKED EXAMPLE:** Isolation check on repo field.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_11_01_cache_key_scope::CacheKey;

pub fn same_scope(a: &CacheKey, b: &CacheKey) -> bool {
    a.repo == b.repo && a.branch == b.branch
}

pub fn may_restore(request: &CacheKey, cached: &CacheKey) -> bool {
    same_scope(request, cached) && request.lock_hash == cached.lock_hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_repo_blocked() {
        let a = CacheKey {
            repo: "org/a".into(),
            branch: "main".into(),
            lock_hash: "1".into(),
        };
        let b = CacheKey {
            repo: "org/b".into(),
            branch: "main".into(),
            lock_hash: "1".into(),
        };
        assert!(!may_restore(&a, &b));
    }

    #[test]
    fn same_ok() {
        let a = CacheKey {
            repo: "org/a".into(),
            branch: "main".into(),
            lock_hash: "1".into(),
        };
        assert!(may_restore(&a, &a));
    }
}

