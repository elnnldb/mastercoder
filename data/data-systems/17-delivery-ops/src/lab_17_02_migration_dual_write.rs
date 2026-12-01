//! Lab 17-02 — Dual-write migration sketch
//!
//! **WHY:** Migrations often dual-write old+new until cutover — consistency is the hard part.
//! **WORKED EXAMPLE:** write hits both stores; flag switches read source.
//! **HARD MODE:** Wipe; add shadow reads; teach expand/contract pattern.

use std::collections::HashMap;

pub struct DualWriteStore {
    pub old: HashMap<String, String>,
    pub new: HashMap<String, String>,
    pub read_new: bool,
}

impl Default for DualWriteStore {
    fn default() -> Self { Self::new() }
}

impl DualWriteStore {
    pub fn new() -> Self {
        Self { old: HashMap::new(), new: HashMap::new(), read_new: false }
    }
    pub fn write(&mut self, key: &str, value: &str) {
        self.old.insert(key.to_string(), value.to_string());
        self.new.insert(key.to_string(), value.to_string());
    }
    pub fn read(&self, key: &str) -> Option<&String> {
        let src = if self.read_new { &self.new } else { &self.old };
        src.get(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dual_write() {
        let mut s = DualWriteStore::new();
        s.write("k", "v");
        assert_eq!(s.read("k").map(|x| x.as_str()), Some("v"));
        s.read_new = true;
        assert_eq!(s.read("k").map(|x| x.as_str()), Some("v"));
        assert_eq!(s.old["k"], s.new["k"]);
    }
}

