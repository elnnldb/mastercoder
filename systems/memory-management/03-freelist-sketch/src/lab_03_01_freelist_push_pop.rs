//! Lab 03-01 — Freelist push/pop
//!
//! **WHY:** Lost free blocks leak forever.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone)]
pub struct FreeBlock { pub offset: usize, pub size: usize }

#[derive(Debug, Default)]
pub struct Freelist { pub blocks: Vec<FreeBlock>, pub max_blocks: usize }

impl Freelist {
    pub fn push(&mut self, b: FreeBlock) -> Result<(), &'static str> {
        if b.size == 0 { return Err("zero-size"); }
        if self.blocks.len() >= self.max_blocks { return Err("table-full"); }
        self.blocks.push(b);
        Ok(())
    }
    pub fn pop_largest(&mut self) -> Option<FreeBlock> {
        let (i, _) = self.blocks.iter().enumerate().max_by_key(|(_, b)| b.size)?;
        Some(self.blocks.remove(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuse_largest() {
        let mut f = Freelist { blocks: vec![], max_blocks: 4 };
        f.push(FreeBlock { offset: 0, size: 16 }).unwrap();
        f.push(FreeBlock { offset: 32, size: 64 }).unwrap();
        let b = f.pop_largest().unwrap();
        assert_eq!(b.size, 64);
    }

    #[test]
    fn full_fail_closed() {
        let mut f = Freelist { blocks: vec![], max_blocks: 1 };
        f.push(FreeBlock { offset: 0, size: 8 }).unwrap();
        assert_eq!(f.push(FreeBlock { offset: 8, size: 8 }), Err("table-full"));
    }

    #[test]
    fn zero_rejected() {
        let mut f = Freelist { blocks: vec![], max_blocks: 2 };
        assert_eq!(f.push(FreeBlock { offset: 0, size: 0 }), Err("zero-size"));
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

