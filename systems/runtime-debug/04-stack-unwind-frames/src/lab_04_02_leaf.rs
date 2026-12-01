//! Lab 04-02 — Leaf vs non-leaf frame heuristic
//! Failure modes: empty · inconsistent

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameKind { Leaf, NonLeaf }

pub fn classify(has_fp: bool, saved_lr: bool) -> FrameKind {
    if has_fp || saved_lr { FrameKind::NonLeaf } else { FrameKind::Leaf }
}

pub fn chain_consistent(kinds: &[FrameKind]) -> Result<(), &'static str> {
    if kinds.is_empty() { return Err("empty"); }
    // innermost may be leaf; others should be non-leaf in this toy
    for k in kinds.iter().skip(1) {
        if *k == FrameKind::Leaf { return Err("inconsistent"); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn class() {
        assert_eq!(classify(false, false), FrameKind::Leaf);
        assert!(chain_consistent(&[FrameKind::Leaf, FrameKind::NonLeaf]).is_ok());
        assert_eq!(chain_consistent(&[FrameKind::NonLeaf, FrameKind::Leaf]), Err("inconsistent"));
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

