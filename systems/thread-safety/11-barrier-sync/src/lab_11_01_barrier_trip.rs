//! Lab 11-01 — Barrier trip
//!
//! **WHY:** Premature trip races workers.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Barrier { pub parties: u16, pub arrived: u16 }

pub fn arrive(b: Barrier) -> Result<Barrier, &'static str> {
    if b.arrived >= b.parties { return Err("already-tripped"); }
    let next = Barrier { arrived: b.arrived + 1, ..b };
    Ok(next)
}

pub fn tripped(b: Barrier) -> bool { b.arrived >= b.parties }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let b = Barrier { parties: 3, arrived: 0 };
        let b2 = arrive(b).unwrap();
        assert_eq!(b2.arrived, 1);
        assert!(!tripped(b2));
    }

    #[test]
    fn over_arrive_closed() {
        let b = Barrier { parties: 1, arrived: 1 };
        assert_eq!(arrive(b), Err("already-tripped"));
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

