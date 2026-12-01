//! Lab 07-01 — Alloc bitmap
//!
//! **WHY:** Tracking live blocks prevents double free logically.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Default)]
pub struct Bitmap { pub words: Vec<u64> }

impl Bitmap {
    pub fn with_slots(n: usize) -> Self {
        let words = (n + 63) / 64;
        Self { words: vec![0; words.max(1)] }
    }
    pub fn set(&mut self, idx: usize, live: bool) {
        let w = idx / 64;
        let b = idx % 64;
        if live { self.words[w] |= 1u64 << b; } else { self.words[w] &= !(1u64 << b); }
    }
    pub fn get(&self, idx: usize) -> bool { (self.words[idx / 64] >> (idx % 64)) & 1 == 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_live() {
        let mut bm = Bitmap::with_slots(100);
        bm.set(7, true);
        assert!(bm.get(7));
        bm.set(7, false);
        assert!(!bm.get(7));
    }

    #[test]
    fn large_index() {
        let mut bm = Bitmap::with_slots(200);
        bm.set(150, true);
        assert!(bm.get(150));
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

