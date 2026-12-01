//! Lab 11-01 — strace attach filter set
//! Failure modes: empty-filter · unknown-syscall · over-cap

use std::collections::BTreeSet;

pub fn build_filter(names: &[&str], max: usize) -> Result<BTreeSet<String>, &'static str> {
    if names.is_empty() { return Err("empty-filter"); }
    if names.len() > max { return Err("over-cap"); }
    let allow = BTreeSet::from([
        "openat","read","write","close","mmap","futex","clone","execve","connect","recvfrom","sendto",
    ].map(String::from));
    let mut out = BTreeSet::new();
    for n in names {
        if n.is_empty() { return Err("empty-filter"); }
        if !allow.contains(*n) { return Err("unknown-syscall"); }
        out.insert((*n).into());
    }
    Ok(out)
}

pub fn match_line(filter: &BTreeSet<String>, line: &str) -> bool {
    filter.iter().any(|s| line.contains(s.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter() {
        let f = build_filter(&["openat", "read"], 8).unwrap();
        assert!(match_line(&f, "openat(AT_FDCWD, \"x\""));
        assert_eq!(build_filter(&["ptrace"], 8), Err("unknown-syscall"));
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

