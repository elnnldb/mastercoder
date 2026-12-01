//! Lab 06-01 — Generation tag validate
//!
//! **WHY:** Stale handles must fail closed before use.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy)]
pub struct Handle { pub index: u32, pub generation: u32 }

#[derive(Debug, Clone, Copy)]
pub struct Slot { pub live_gen: u32, pub allocated: bool }

pub fn validate(h: Handle, slot: Slot) -> Result<(), &'static str> {
    if !slot.allocated { return Err("freed"); }
    if h.generation != slot.live_gen { return Err("stale-gen"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_when_fresh() {
        let h = Handle { index: 1, generation: 3 };
        let s = Slot { live_gen: 3, allocated: true };
        assert!(validate(h, s).is_ok());
    }

    #[test]
    fn stale_closed() {
        let h = Handle { index: 1, generation: 2 };
        let s = Slot { live_gen: 3, allocated: true };
        assert_eq!(validate(h, s), Err("stale-gen"));
    }

    #[test]
    fn freed_closed() {
        let h = Handle { index: 0, generation: 1 };
        let s = Slot { live_gen: 1, allocated: false };
        assert_eq!(validate(h, s), Err("freed"));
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

