//! Lab 05-02 — TTL + singleflight stampede guard
//!
//! **WHY:** TTL expiry stampede thunders the origin. Singleflight collapses reloaders.
//! **WORKED EXAMPLE:** two loads for same key → loader called once while fresh.
//! **HARD MODE:** Wipe; add soft TTL / early refresh; teach probabilistic early expire.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

pub struct TtlSingleflight<K, V> {
    ttl_s: f64,
    clock: Box<dyn Fn() -> f64>,
    store: HashMap<K, (V, f64)>,
    inflight: HashSet<K>,
    pub loads: usize,
}

impl<K: Eq + Hash + Clone, V: Clone> TtlSingleflight<K, V> {
    pub fn new(ttl_s: f64, clock: impl Fn() -> f64 + 'static) -> Self {
        Self {
            ttl_s,
            clock: Box::new(clock),
            store: HashMap::new(),
            inflight: HashSet::new(),
            loads: 0,
        }
    }
    pub fn get_or_load<F: FnOnce() -> V>(&mut self, key: K, loader: F) -> V {
        let now = (self.clock)();
        if let Some((v, exp)) = self.store.get(&key) {
            if *exp > now {
                return v.clone();
            }
        }
        if self.inflight.contains(&key) {
            if let Some((v, _)) = self.store.get(&key) {
                return v.clone();
            }
        }
        self.inflight.insert(key.clone());
        self.loads += 1;
        let value = loader();
        self.store.insert(key.clone(), (value.clone(), now + self.ttl_s));
        self.inflight.remove(&key);
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    #[test]
    fn ttl_and_singleflight() {
        let n = Rc::new(Cell::new(0));
        let now = Rc::new(Cell::new(0.0));
        let clock_now = now.clone();
        let mut c = TtlSingleflight::new(10.0, move || clock_now.get());
        let n1 = n.clone();
        assert_eq!(c.get_or_load("k".to_string(), || { n1.set(n1.get() + 1); "v".to_string() }), "v");
        let n2 = n.clone();
        assert_eq!(c.get_or_load("k".to_string(), || { n2.set(n2.get() + 1); "v".to_string() }), "v");
        assert_eq!(c.loads, 1);
        now.set(11.0);
        let n3 = n.clone();
        assert_eq!(c.get_or_load("k".to_string(), || { n3.set(n3.get() + 1); "v".to_string() }), "v");
        assert_eq!(c.loads, 2);
    }
}
