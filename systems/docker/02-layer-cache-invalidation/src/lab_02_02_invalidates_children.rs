//! Lab 02-02 — invalidates children
//!
//! **WHY:** Production container image/runtime policy requires fail-closed validation and multi-case gates.
//! **HARD MODE:** Wipe; rebuild from failure modes.
//!
//! Failure modes: empty-input · over-cap · deny-path · unknown-token

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    pub allow: BTreeMap<String, u32>,
    pub max_items: usize,
    pub strict: bool,
}

impl Policy {
    pub fn new(max_items: usize, strict: bool) -> Result<Self, &'static str> {
        if max_items == 0 { return Err("zero-cap"); }
        Ok(Self { allow: BTreeMap::new(), max_items, strict })
    }

    pub fn permit(&mut self, key: &str, weight: u32) -> Result<(), &'static str> {
        if key.trim().is_empty() { return Err("empty-input"); }
        if weight == 0 { return Err("zero-weight"); }
        if self.allow.len() >= self.max_items && !self.allow.contains_key(key) {
            return Err("over-cap");
        }
        self.allow.insert(key.into(), weight);
        Ok(())
    }

    pub fn decide(&self, key: &str, cost: u32) -> Result<u32, &'static str> {
        if key.trim().is_empty() { return Err("empty-input"); }
        match self.allow.get(key) {
            Some(w) if cost <= *w => Ok(*w - cost),
            Some(_) => Err("deny-path"),
            None if self.strict => Err("unknown-token"),
            None => Err("deny-path"),
        }
    }
}

pub fn parse_kv_list(raw: &str, max: usize) -> Result<Vec<(String, u32)>, &'static str> {
    if raw.trim().is_empty() { return Err("empty-input"); }
    let mut out = Vec::new();
    for part in raw.split(',') {
        if out.len() >= max { return Err("over-cap"); }
        let part = part.trim();
        if part.is_empty() { continue; }
        let (k, v) = part.split_once('=').ok_or("unknown-token")?;
        if k.is_empty() { return Err("empty-input"); }
        let v: u32 = v.parse().map_err(|_| "unknown-token")?;
        out.push((k.into(), v));
    }
    if out.is_empty() { return Err("empty-input"); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permit_and_decide() {
        let mut p = Policy::new(2, true).unwrap();
        p.permit("a", 10).unwrap();
        assert_eq!(p.decide("a", 3).unwrap(), 7);
        assert_eq!(p.decide("a", 11), Err("deny-path"));
        assert_eq!(p.decide("missing", 1), Err("unknown-token"));
    }

    #[test]
    fn caps_and_parse() {
        let mut p = Policy::new(1, true).unwrap();
        p.permit("a", 1).unwrap();
        assert_eq!(p.permit("b", 1), Err("over-cap"));
        assert_eq!(Policy::new(0, true), Err("zero-cap"));
        let kv = parse_kv_list("x=2,y=3", 8).unwrap();
        assert_eq!(kv.len(), 2);
        assert_eq!(parse_kv_list("", 8), Err("empty-input"));
        assert_eq!(parse_kv_list("a=1,b=2,c=3", 2), Err("over-cap"));
    }
}
