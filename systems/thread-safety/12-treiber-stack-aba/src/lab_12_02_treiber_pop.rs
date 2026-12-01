//! Lab 12-02 — Treiber pop sketch
//!
//! **WHY:** Pop empty must fail closed.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


use crate::lab_12_01_treiber_push::{TaggedPtr, TreiberStack};

pub fn pop_stack(s: &mut TreiberStack) -> Result<TaggedPtr, &'static str> {
    s.head.take().ok_or("empty")
}

#[cfg(test)]
mod tests {
    use super::pop_stack;
    use crate::lab_12_01_treiber_push::TreiberStack;

    #[test]
    fn pop_lifo() {
        let mut s = TreiberStack::default();
        s.push(1, 0).unwrap();
        s.push(2, 0).unwrap();
        assert_eq!(pop_stack(&mut s).unwrap().index, 2);
    }

    #[test]
    fn empty_closed() { assert_eq!(pop_stack(&mut TreiberStack::default()), Err("empty")); }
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

