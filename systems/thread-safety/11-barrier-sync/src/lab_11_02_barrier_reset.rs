//! Lab 11-02 — Barrier reset
//!
//! **WHY:** Epoch must reset after trip.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn reset(b: crate::lab_11_01_barrier_trip::Barrier) -> Result<crate::lab_11_01_barrier_trip::Barrier, &'static str> {
    if b.arrived < b.parties { return Err("not-tripped"); }
    Ok(crate::lab_11_01_barrier_trip::Barrier { arrived: 0, ..b })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_11_01_barrier_trip::Barrier;

    #[test]
    fn resets() {
        let b = Barrier { parties: 2, arrived: 2 };
        let r = reset(b).unwrap();
        assert_eq!(r.arrived, 0);
    }

    #[test]
    fn early_reset_closed() {
        let b = Barrier { parties: 3, arrived: 1 };
        assert_eq!(reset(b), Err("not-tripped"));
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

