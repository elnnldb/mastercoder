//! Versioned KV + lease expire/renew (host façade).

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
#[derive(PartialEq, Eq)]
pub struct Entry { pub value: String, pub version: u64, pub lease_until: u64 }

#[derive(Debug, Default)]
pub struct Kv { pub map: BTreeMap<String, Entry>, pub next_ver: u64 }

impl Kv {
    pub fn put(&mut self, key: &str, value: &str, now: u64, ttl: u64) -> Result<u64, &'static str> {
        if key.is_empty() || value.is_empty() { return Err("empty"); }
        if ttl == 0 { return Err("zero-ttl"); }
        self.next_ver += 1;
        let v = self.next_ver;
        self.map.insert(key.into(), Entry { value: value.into(), version: v, lease_until: now + ttl });
        Ok(v)
    }
    pub fn get(&self, key: &str, now: u64) -> Result<&Entry, &'static str> {
        let e = self.map.get(key).ok_or("missing")?;
        if now >= e.lease_until { return Err("expired"); }
        Ok(e)
    }
    pub fn renew(&mut self, key: &str, now: u64, ttl: u64) -> Result<(), &'static str> {
        if ttl == 0 { return Err("zero-ttl"); }
        let e = self.map.get_mut(key).ok_or("missing")?;
        if now >= e.lease_until { return Err("expired"); }
        e.lease_until = now + ttl;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lease_lifecycle() {
        let mut k = Kv::default();
        k.put("a", "1", 0, 10).unwrap();
        assert_eq!(k.get("a", 5).unwrap().value, "1");
        assert_eq!(k.get("a", 10), Err("expired"));
        k.put("a", "2", 10, 10).unwrap();
        k.renew("a", 12, 20).unwrap();
        assert!(k.get("a", 30).is_ok());
    }
}
