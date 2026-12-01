//! Lab 03-02 — Diff two register snapshots
//! Failure modes: arch-mismatch · empty

use std::collections::BTreeMap;

pub fn diff(a: &[( &str, u64)], b: &[( &str, u64)]) -> Result<BTreeMap<String, (u64, u64)>, &'static str> {
    if a.is_empty() || b.is_empty() { return Err("empty"); }
    let mb: BTreeMap<_, _> = b.iter().map(|(k,v)| (*k,*v)).collect();
    let mut out = BTreeMap::new();
    for (k, v) in a {
        if let Some(nv) = mb.get(k) {
            if *nv != *v { out.insert((*k).into(), (*v, *nv)); }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_changes() {
        let d = diff(&[("pc", 1), ("x0", 0)], &[("pc", 2), ("x0", 0)]).unwrap();
        assert_eq!(d.get("pc"), Some(&(1, 2)));
        assert!(!d.contains_key("x0"));
    }
}


pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() { Err("empty") } else { Ok(s) }
}

pub fn clamp_u64(v: u64, max: u64) -> Result<u64, &'static str> {
    if max == 0 { return Err("zero-max"); }
    if v > max { Err("over-max") } else { Ok(v) }
}

#[cfg(test)]
mod hardened_extra {
    use super::*;
    #[test]
    fn empty_and_clamp() {
        assert_eq!(reject_empty(" "), Err("empty"));
        assert_eq!(clamp_u64(9, 5), Err("over-max"));
        assert_eq!(clamp_u64(3, 5).unwrap(), 3);
    }
}

