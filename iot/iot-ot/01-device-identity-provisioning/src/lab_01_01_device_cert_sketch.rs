//! Lab 01-01 — Device identity sketch
//!
//! **WHY:** Devices need stable identities — serial + pubkey fingerprint, not IP.
//! **WORKED EXAMPLE:** register device; fingerprint derives from public key material.
//! **HARD MODE:** Wipe; rotate keys; teach bootstrap trust.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceId {
    pub serial: String,
    pub fingerprint: String,
}

pub fn fingerprint(public_key_pem: &str) -> String {
    let mut h = DefaultHasher::new();
    public_key_pem.hash(&mut h);
    format!("{:016x}", h.finish())
}

pub fn register(serial: &str, public_key_pem: &str) -> DeviceId {
    DeviceId { serial: serial.to_string(), fingerprint: fingerprint(public_key_pem) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity() {
        let d = register("SN-1", "PUBKEY");
        assert_eq!(d.serial, "SN-1");
        assert_eq!(d.fingerprint, fingerprint("PUBKEY"));
    }
}

