//! Lab 04-01 — Stack unwind from frame records
//! Failure modes: cycle · depth-cap · bad-fp

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame { pub fp: u64, pub ret: u64 }

pub fn unwind(frames: &[Frame], max_depth: usize) -> Result<Vec<u64>, &'static str> {
    if max_depth == 0 { return Err("depth-cap"); }
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (i, f) in frames.iter().enumerate() {
        if i >= max_depth { return Err("depth-cap"); }
        if f.fp == 0 { return Err("bad-fp"); }
        if !seen.insert(f.fp) { return Err("cycle"); }
        out.push(f.ret);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unwinds() {
        let frames = [Frame { fp: 1, ret: 0x10 }, Frame { fp: 2, ret: 0x20 }];
        assert_eq!(unwind(&frames, 8).unwrap(), vec![0x10, 0x20]);
        assert_eq!(unwind(&[Frame { fp: 1, ret: 1 }, Frame { fp: 1, ret: 2 }], 8), Err("cycle"));
        assert_eq!(unwind(&[Frame { fp: 0, ret: 1 }], 8), Err("bad-fp"));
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

