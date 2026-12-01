//! Lab 11-02 — Syscall error histogram from strace lines
//! Failure modes: empty · bad-line · over-cap

use std::collections::BTreeMap;

pub fn err_hist(lines: &[&str], max: usize) -> Result<BTreeMap<String, u32>, &'static str> {
    if lines.is_empty() { return Err("empty"); }
    if lines.len() > max { return Err("over-cap"); }
    let mut m = BTreeMap::new();
    for line in lines {
        if !line.contains('(') { return Err("bad-line"); }
        if let Some(i) = line.rfind('=') {
            let rhs = line[i+1..].trim();
            if rhs.starts_with('-') {
                let name = line.split('(').next().unwrap_or("").trim();
                if name.is_empty() { return Err("bad-line"); }
                *m.entry(name.to_string()).or_insert(0) += 1;
            }
        }
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hist() {
        let h = err_hist(&["openat(x) = -1 ENOENT", "read(3) = 10", "connect(y) = -1 ECONNREFUSED"], 10).unwrap();
        assert_eq!(h.get("openat"), Some(&1));
        assert_eq!(h.get("connect"), Some(&1));
        assert!(!h.contains_key("read"));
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

