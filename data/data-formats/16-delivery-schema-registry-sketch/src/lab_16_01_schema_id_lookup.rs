//! Lab 16-01 — Schema id lookup
//!
//! **WHY:** Schema registries map ids → schemas for decode.
//! **WORKED EXAMPLE:** register then lookup by id.
//! **HARD MODE:** Rebuild registry map.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schema { pub id: u32, pub name: String, pub body: String }

#[derive(Default)]
pub struct Registry { by_id: HashMap<u32, Schema>, next: u32 }

impl Registry {
    pub fn new() -> Self { Self { by_id: HashMap::new(), next: 1 } }
    pub fn register(&mut self, name: &str, body: &str) -> u32 {
        let id = self.next; self.next += 1;
        self.by_id.insert(id, Schema { id, name: name.into(), body: body.into() });
        id
    }
    pub fn get(&self, id: u32) -> Option<&Schema> { self.by_id.get(&id) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup() {
        let mut r = Registry::new();
        let id = r.register("User", "message User { string name = 1; }");
        assert_eq!(r.get(id).unwrap().name, "User");
        assert!(r.get(999).is_none());
    }
}
