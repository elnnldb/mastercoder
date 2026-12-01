//! Lab 10-02 — Method dispatch table
//!
//! **WHY:** Open default routes become confused-deputy bugs.
//! **HARD MODE:** Wipe; rebuild DispatchTable.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct DispatchTable {
    map: HashMap<String, &'static str>, // key → handler name
}

impl DispatchTable {
    pub fn insert(&mut self, service: &str, method: &str, handler: &'static str) {
        self.map.insert(format!("{service}/{method}"), handler);
    }

    pub fn dispatch(&self, service: &str, method: &str) -> Result<&'static str, &'static str> {
        self.map
            .get(&format!("{service}/{method}"))
            .copied()
            .ok_or("method-not-found")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_and_misses() {
        let mut d = DispatchTable::default();
        d.insert("pkg.Greeter", "SayHello", "say_hello");
        assert_eq!(d.dispatch("pkg.Greeter", "SayHello"), Ok("say_hello"));
        assert_eq!(d.dispatch("pkg.Greeter", "Foo"), Err("method-not-found"));
    }
}
