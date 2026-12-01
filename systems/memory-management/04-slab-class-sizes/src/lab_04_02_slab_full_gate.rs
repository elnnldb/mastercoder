//! Lab 04-02 — Slab full gate
//!
//! **WHY:** Allocating from full slabs corrupts metadata.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy)]
pub struct Slab { pub capacity: u16, pub used: u16 }

pub fn admit_alloc(s: Slab) -> Result<(), &'static str> {
    if s.capacity == 0 { return Err("disabled"); }
    if s.used >= s.capacity { return Err("full"); }
    Ok(())
}

pub fn after_alloc(s: Slab) -> Slab { Slab { used: s.used.saturating_add(1), ..s } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admits_free_slot() {
        let s = Slab { capacity: 4, used: 2 };
        assert!(admit_alloc(s).is_ok());
    }

    #[test]
    fn full_closed() {
        let s = Slab { capacity: 2, used: 2 };
        assert_eq!(admit_alloc(s), Err("full"));
    }

    #[test]
    fn disabled_closed() {
        let s = Slab { capacity: 0, used: 0 };
        assert_eq!(admit_alloc(s), Err("disabled"));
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

