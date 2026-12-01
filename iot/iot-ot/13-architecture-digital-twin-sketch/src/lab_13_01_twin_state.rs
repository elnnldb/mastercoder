//! Lab 13-01 — Digital twin state
//!
//! **WHY:** A twin mirrors device reported state for apps that cannot talk to the wire.
//! **WORKED EXAMPLE:** update reported fields; snapshot returns copy.
//! **HARD MODE:** Wipe; add schema version; teach twin vs shadow naming.

use std::collections::HashMap;

pub struct Twin {
    pub device_id: String,
    pub reported: HashMap<String, String>,
}

impl Twin {
    pub fn new(device_id: &str) -> Self {
        Self { device_id: device_id.into(), reported: HashMap::new() }
    }
    pub fn update_reported(&mut self, fields: impl IntoIterator<Item = (String, String)>) {
        self.reported.extend(fields);
    }
    pub fn snapshot(&self) -> HashMap<String, String> {
        self.reported.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twin() {
        let mut t = Twin::new("d1");
        t.update_reported([("temp".into(), "22".into()), ("online".into(), "true".into())]);
        let snap = t.snapshot();
        assert_eq!(snap.get("temp").map(|s| s.as_str()), Some("22"));
        assert_eq!(snap.get("online").map(|s| s.as_str()), Some("true"));
    }
}

