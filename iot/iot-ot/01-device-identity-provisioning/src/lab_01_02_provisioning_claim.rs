//! Lab 01-02 — Provisioning claim token
//!
//! **WHY:** Claim tokens bind a device to a tenant once — replay must fail.
//! **WORKED EXAMPLE:** claim once succeeds; second claim rejected.
//! **HARD MODE:** Wipe; add expiry; teach factory vs field provisioning.

use std::collections::{HashMap, HashSet};

pub struct Provisioner {
    claimed: HashSet<String>,
    pub registry: HashMap<String, String>,
}

impl Default for Provisioner {
    fn default() -> Self { Self::new() }
}

impl Provisioner {
    pub fn new() -> Self { Self { claimed: HashSet::new(), registry: HashMap::new() } }
    pub fn claim(&mut self, device_serial: &str, token: &str, tenant: &str) -> bool {
        if !token.starts_with("claim:") { return false; }
        if self.claimed.contains(device_serial) { return false; }
        self.claimed.insert(device_serial.to_string());
        self.registry.insert(device_serial.to_string(), tenant.to_string());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claim_once() {
        let mut p = Provisioner::new();
        assert!(p.claim("d1", "claim:abc", "t1"));
        assert!(!p.claim("d1", "claim:abc", "t2"));
        assert_eq!(p.registry["d1"], "t1");
    }
}

