//! Lab 13-01 — Local transaction sketch
//!
//! **WHY:** Local ACID is the foundation — sagas exist because distributed ACID is hard.
//! **WORKED EXAMPLE:** commit persists; rollback discards staged writes.
//! **HARD MODE:** Wipe; add isolation levels note; teach dirty reads.

use std::collections::HashMap;

pub struct LocalTxn {
    pub data: HashMap<String, i32>,
    staging: Option<HashMap<String, i32>>,
}

impl Default for LocalTxn {
    fn default() -> Self { Self::new() }
}

impl LocalTxn {
    pub fn new() -> Self { Self { data: HashMap::new(), staging: None } }
    pub fn begin(&mut self) { self.staging = Some(self.data.clone()); }
    pub fn set(&mut self, key: &str, value: i32) {
        let st = self.staging.as_mut().expect("no txn");
        st.insert(key.to_string(), value);
    }
    pub fn commit(&mut self) {
        self.data = self.staging.take().expect("no txn");
    }
    pub fn rollback(&mut self) { self.staging = None; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn txn() {
        let mut t = LocalTxn::new();
        t.begin();
        t.set("a", 1);
        t.rollback();
        assert!(!t.data.contains_key("a"));
        t.begin();
        t.set("a", 2);
        t.commit();
        assert_eq!(t.data["a"], 2);
    }
}

