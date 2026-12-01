//! Lab 19-02 — Metrics counters
//!
//! # Learn the hard way
//!
//! Counters are monotonic. Labels are part of the series key — colliding
//! label sets silently merge observations. Keep the registry in-process.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct CounterRegistry {
    inner: Arc<Mutex<HashMap<String, u64>>>,
}

impl CounterRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    fn series_key(name: &str, labels: &[(&str, &str)]) -> String {
        let mut parts: Vec<String> = labels
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        parts.sort();
        format!("{name}|{}", parts.join(","))
    }

    pub fn add(&self, name: &str, labels: &[(&str, &str)], delta: u64) {
        let key = Self::series_key(name, labels);
        let mut g = self.inner.lock().expect("counter lock");
        *g.entry(key).or_insert(0) += delta;
    }

    pub fn get(&self, name: &str, labels: &[(&str, &str)]) -> u64 {
        let key = Self::series_key(name, labels);
        self.inner
            .lock()
            .expect("counter lock")
            .get(&key)
            .copied()
            .unwrap_or(0)
    }

    pub fn snapshot(&self) -> HashMap<String, u64> {
        self.inner.lock().expect("counter lock").clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increments_by_label() {
        let c = CounterRegistry::new();
        c.add("http_requests", &[("route", "/a"), ("code", "200")], 1);
        c.add("http_requests", &[("code", "200"), ("route", "/a")], 2);
        c.add("http_requests", &[("route", "/a"), ("code", "500")], 1);
        assert_eq!(c.get("http_requests", &[("route", "/a"), ("code", "200")]), 3);
        assert_eq!(c.get("http_requests", &[("route", "/a"), ("code", "500")]), 1);
        assert_eq!(c.get("http_requests", &[("route", "/missing"), ("code", "200")]), 0);
    }
}
