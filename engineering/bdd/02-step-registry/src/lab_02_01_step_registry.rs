//! Lab 02-01 — Register step pattern
//!
//! **WHY:** Duplicate patterns corrupt routing.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


use std::collections::HashMap;

pub struct StepRegistry {
    pub map: HashMap<String, u32>,
    pub cap: usize,
}

impl StepRegistry {
    pub fn new(cap: usize) -> Self {
        Self { map: HashMap::new(), cap }
    }

    pub fn register(&mut self, pattern: &str, id: u32) -> Result<(), &'static str> {
        if pattern.is_empty() {
            return Err("empty-pattern");
        }
        if self.map.len() >= self.cap {
            return Err("cap");
        }
        if self.map.contains_key(pattern) {
            return Err("duplicate");
        }
        self.map.insert(pattern.to_string(), id);
        Ok(())
    }

    pub fn resolve(&self, pattern: &str) -> Option<u32> {
        self.map.get(pattern).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_resolve() {
        let mut r = StepRegistry::new(10);
        r.register("^user logs in$", 1).unwrap();
        assert_eq!(r.resolve("^user logs in$"), Some(1));
    }

    #[test]
    fn duplicate_fail() {
        let mut r = StepRegistry::new(10);
        r.register("a", 1).unwrap();
        assert_eq!(r.register("a", 2), Err("duplicate"));
    }
}
