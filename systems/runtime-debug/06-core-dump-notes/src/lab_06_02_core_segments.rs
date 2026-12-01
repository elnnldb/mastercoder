//! Lab 06-02 — Core PT_LOAD segment bounds
//! Failure modes: overlap · empty · bad-perms

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seg { pub vaddr: u64, pub memsz: u64, pub read: bool, pub write: bool }

pub fn validate_segs(segs: &[Seg]) -> Result<(), &'static str> {
    if segs.is_empty() { return Err("empty"); }
    let mut ordered = segs.to_vec();
    ordered.sort_by_key(|s| s.vaddr);
    for s in &ordered {
        if s.memsz == 0 { return Err("empty"); }
        if !s.read && !s.write { return Err("bad-perms"); }
    }
    for w in ordered.windows(2) {
        let end = w[0].vaddr.saturating_add(w[0].memsz);
        if end > w[1].vaddr { return Err("overlap"); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates() {
        let ok = [Seg { vaddr: 0x1000, memsz: 0x100, read: true, write: false }, Seg { vaddr: 0x2000, memsz: 0x100, read: true, write: true }];
        assert!(validate_segs(&ok).is_ok());
        let bad = [Seg { vaddr: 0x1000, memsz: 0x2000, read: true, write: false }, Seg { vaddr: 0x1500, memsz: 0x100, read: true, write: false }];
        assert_eq!(validate_segs(&bad), Err("overlap"));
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

