//! Lab 13-02 — turn allocate
//!
//! **WHY:** Allocate response sketch: success + relay fields.
//! **WORKED EXAMPLE:** Structure-only TURN allocate result.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_13_01_relay_addr::{relay_addr, RelayAddr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocateResult {
    pub success: bool,
    pub relay: Option<RelayAddr>,
}

pub fn allocate_ok(ip: &str, port: u16) -> AllocateResult {
    match relay_addr(ip, port) {
        Ok(r) => AllocateResult {
            success: true,
            relay: Some(r),
        },
        Err(_) => AllocateResult {
            success: false,
            relay: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocate() {
        let a = allocate_ok("198.51.100.2", 50000);
        assert!(a.success);
        assert_eq!(a.relay.unwrap().ip, "198.51.100.2");
        assert!(!allocate_ok("", 1).success);
    }
}

