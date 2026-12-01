//! Lab 08-02 — Summarize memcheck by kind
//! Failure modes: empty · over-cap

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Ord, PartialOrd)]
pub enum K { IR, IW, UU, IF, MF }

pub fn summarize(kinds: &[K], max: usize) -> Result<BTreeMap<K, u32>, &'static str> {
    if kinds.is_empty() { return Err("empty"); }
    if kinds.len() > max { return Err("over-cap"); }
    let mut m = BTreeMap::new();
    for k in kinds { *m.entry(*k).or_insert(0) += 1; }
    Ok(m)
}

pub fn fail_gate(counts: &BTreeMap<K, u32>) -> Result<(), &'static str> {
    if counts.values().any(|c| *c > 0) { Err("memcheck-errors") } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn summary() {
        let m = summarize(&[K::IR, K::IR, K::UU], 10).unwrap();
        assert_eq!(m.get(&K::IR), Some(&2));
        assert_eq!(fail_gate(&m), Err("memcheck-errors"));
        assert_eq!(summarize(&[], 10), Err("empty"));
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

