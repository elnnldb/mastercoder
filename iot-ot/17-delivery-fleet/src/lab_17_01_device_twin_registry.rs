//! Lab 17-01 — Device twin registry
//!
//! **WHY:** Fleet ops need a registry of twins — inventory is delivery infrastructure.
//! **WORKED EXAMPLE:** register/get/list by tenant.
//! **HARD MODE:** Wipe; add tags/search; teach soft-delete.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Twin {
    pub device_id: String,
    pub reported: HashMap<String, String>,
}

impl Twin {
    pub fn new(device_id: &str) -> Self {
        Self { device_id: device_id.into(), reported: HashMap::new() }
    }
}

pub struct TwinRegistry {
    by_id: HashMap<String, Twin>,
    tenant: HashMap<String, String>,
}

impl Default for TwinRegistry {
    fn default() -> Self { Self::new() }
}

impl TwinRegistry {
    pub fn new() -> Self { Self { by_id: HashMap::new(), tenant: HashMap::new() } }
    pub fn register(&mut self, device_id: &str, tenant: &str) -> &Twin {
        self.by_id.insert(device_id.into(), Twin::new(device_id));
        self.tenant.insert(device_id.into(), tenant.into());
        &self.by_id[device_id]
    }
    pub fn get(&self, device_id: &str) -> Option<&Twin> {
        self.by_id.get(device_id)
    }
    pub fn list_tenant(&self, tenant: &str) -> Vec<String> {
        self.tenant.iter().filter(|(_, t)| *t == tenant).map(|(d, _)| d.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry() {
        let mut r = TwinRegistry::new();
        r.register("d1", "acme");
        r.register("d2", "acme");
        r.register("d3", "other");
        assert!(r.get("d1").is_some());
        let mut acme = r.list_tenant("acme");
        acme.sort();
        assert_eq!(acme, vec!["d1".to_string(), "d2".to_string()]);
    }
}

