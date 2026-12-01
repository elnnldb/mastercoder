//! Lab 05-01 — Blocking client surface
//!
//! **WHY:** Many consumers want sync I/O. A blocking façade should be first-class,
//! not an afterthought that blocks the async runtime incorrectly.
//! **WORKED EXAMPLE:** in-memory transport + blocking Client::get.
//! **HARD MODE:** rebuild; keep transport injectable.

use std::collections::HashMap;

pub trait Transport {
    fn send(&self, method: &str, path: &str) -> Result<String, String>;
}

pub struct MapTransport {
    pub routes: HashMap<String, String>,
}

impl Transport for MapTransport {
    fn send(&self, method: &str, path: &str) -> Result<String, String> {
        let key = format!("{method} {path}");
        self.routes
            .get(&key)
            .cloned()
            .ok_or_else(|| format!("no route: {key}"))
    }
}

pub struct BlockingClient<T: Transport> {
    transport: T,
}

impl<T: Transport> BlockingClient<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    pub fn get(&self, path: &str) -> Result<String, String> {
        self.transport.send("GET", path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocking_get() {
        let mut routes = HashMap::new();
        routes.insert("GET /v1/me".into(), "{\"id\":1}".into());
        let c = BlockingClient::new(MapTransport { routes });
        assert_eq!(c.get("/v1/me").unwrap(), "{\"id\":1}");
        assert!(c.get("/missing").is_err());
    }
}
