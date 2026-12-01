//! Lab 02-01 — Bump arena alloc
//!
//! **WHY:** Misaligned bump pointers corrupt downstream types.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone)]
pub struct BumpArena { pub buf: Vec<u8>, pub offset: usize }

impl BumpArena {
    pub fn new(cap: usize) -> Self { Self { buf: vec![0; cap], offset: 0 } }
    pub fn alloc(&mut self, size: usize, align: usize) -> Result<usize, &'static str> {
        if size == 0 || align == 0 || !align.is_power_of_two() { return Err("bad-request"); }
        let start = (self.offset + align - 1) & !(align - 1);
        let end = start.saturating_add(size);
        if end > self.buf.len() { return Err("oom"); }
        self.offset = end;
        Ok(start)
    }
    pub fn reset(&mut self) { self.offset = 0; }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bumps_with_align() {
        let mut a = BumpArena::new(64);
        assert_eq!(a.alloc(7, 8).unwrap(), 0);
        assert_eq!(a.alloc(7, 8).unwrap(), 8);
    }

    #[test]
    fn oom_fail_closed() {
        let mut a = BumpArena::new(8);
        assert_eq!(a.alloc(16, 1), Err("oom"));
    }

    #[test]
    fn reset_reuses() {
        let mut a = BumpArena::new(32);
        let _ = a.alloc(10, 1).unwrap();
        a.reset();
        assert_eq!(a.alloc(10, 1).unwrap(), 0);
    }
}

/// Secondary gate used in ship checklists — unknown labels fail closed.
pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "ok" => Ok("ok"),
        "warn" => Ok("warn"),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(a: u32, b: u32, cap: u32) -> Result<u32, &'static str> {
    if a > cap || b > cap { return Err("component-over-cap"); }
    let sum = a.saturating_add(b);
    if sum > cap { return Err("sum-over-cap"); }
    Ok(sum)
}

#[cfg(test)]
mod hardened_cases {
    use super::*;

    #[test]
    fn unknown_label_closed() {
        assert_eq!(reject_unknown_label("mystery"), Err("unknown-label"));
        assert_eq!(reject_unknown_label(""), Err("empty-label"));
    }

    #[test]
    fn combine_respects_cap() {
        assert_eq!(combine_scores(30, 40, 100).unwrap(), 70);
        assert_eq!(combine_scores(60, 60, 100), Err("sum-over-cap"));
    }

    #[test]
    fn component_cap_closed() {
        assert_eq!(combine_scores(101, 1, 100), Err("component-over-cap"));
    }
}

