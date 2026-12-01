//! Lab 06-02 — Bump generation on free
//!
//! **WHY:** Reused indices without gen bumps enable UAF logically.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn free_slot(slot: &mut u32, allocated: &mut bool) {
    *allocated = false;
    *slot = slot.saturating_add(1);
}

pub fn reuse_index(allocated: bool, generation: u32, observed: u32) -> bool {
    allocated && generation == observed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_increments_gen() {
        let mut gen = 1u32;
        let mut alloc = true;
        free_slot(&mut gen, &mut alloc);
        assert_eq!(gen, 2);
        assert!(!alloc);
    }

    #[test]
    fn stale_index_not_reused() {
        assert!(!reuse_index(true, 2, 1));
        assert!(reuse_index(true, 2, 2));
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

