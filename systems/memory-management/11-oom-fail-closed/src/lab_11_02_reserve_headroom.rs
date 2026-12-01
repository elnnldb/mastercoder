//! Lab 11-02 — Reserve headroom
//!
//! **WHY:** Allocating last byte prevents recovery paths.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn reserve_ok(avail: u64, requested: u64, headroom: u64) -> bool {
    requested.saturating_add(headroom) <= avail
}

pub fn effective_cap(avail: u64, headroom: u64) -> u64 {
    avail.saturating_sub(headroom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_headroom() {
        assert!(!reserve_ok(100, 95, 10));
        assert!(reserve_ok(100, 80, 10));
    }

    #[test]
    fn effective() { assert_eq!(effective_cap(100, 15), 85); }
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

