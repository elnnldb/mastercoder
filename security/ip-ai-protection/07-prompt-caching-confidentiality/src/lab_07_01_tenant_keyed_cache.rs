//! Lab 07-01 — Tenant-keyed cache
//!
//! **WHY:** Prompt caches without tenant keys leak confidential prompts across customers.
//! **WORKED EXAMPLE:** Cache key = tenant_id || prompt_hash; get/put scoped.
//! **HARD MODE:** Wipe; rebuild CacheKey + TenantCache.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CacheKey {
    pub tenant_id: String,
    pub prompt_hash: u64,
}

pub fn prompt_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[derive(Default)]
pub struct TenantCache {
    map: HashMap<CacheKey, String>,
}

impl TenantCache {
    pub fn put(&mut self, tenant_id: &str, prompt: &str, value: String) {
        let key = CacheKey {
            tenant_id: tenant_id.into(),
            prompt_hash: prompt_hash(prompt),
        };
        self.map.insert(key, value);
    }

    pub fn get(&self, tenant_id: &str, prompt: &str) -> Option<&String> {
        let key = CacheKey {
            tenant_id: tenant_id.into(),
            prompt_hash: prompt_hash(prompt),
        };
        self.map.get(&key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scoped_hit() {
        let mut c = TenantCache::default();
        c.put("t1", "secret prompt", "resp".into());
        assert_eq!(c.get("t1", "secret prompt").map(|s| s.as_str()), Some("resp"));
        assert!(c.get("t2", "secret prompt").is_none());
    }
}
