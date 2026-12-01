//! Lab 11-01 — Authn capability tags
//!
//! **WHY:** Devices present capability tags — authorize actions by tag set, not IP trust.
//! **WORKED EXAMPLE:** missing 'write' tag denies setpoint.
//! **HARD MODE:** Wipe; add expiry; teach least privilege for devices.

use std::collections::{HashMap, HashSet};

pub struct DeviceSession {
    pub tags: HashSet<String>,
}

impl DeviceSession {
    pub fn new(tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { tags: tags.into_iter().map(Into::into).collect() }
    }
    pub fn authorize(&self, action: &str) -> bool {
        let need: HashMap<&str, &str> = HashMap::from([
            ("read", "read"),
            ("write_setpoint", "write"),
            ("firmware", "ota"),
        ]);
        need.get(action).map(|t| self.tags.contains(*t)).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tags() {
        let s = DeviceSession::new(["read"]);
        assert!(s.authorize("read"));
        assert!(!s.authorize("write_setpoint"));
    }
}

