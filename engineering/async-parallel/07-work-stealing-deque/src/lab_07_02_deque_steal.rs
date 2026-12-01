//! Lab 07-02 — Deque steal
//!
//! **WHY:** Stealers take from the cold end.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn steal(d: &mut crate::lab_07_01_deque_owner::WorkDeque) -> Result<u64, &'static str> {
    if d.stack.is_empty() { return Err("empty"); }
    let id = d.stack.remove(0);
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_07_01_deque_owner::WorkDeque;

    #[test]
    fn steals_oldest() {
        let mut d = WorkDeque { stack: vec![1, 2, 3] };
        assert_eq!(steal(&mut d).unwrap(), 1);
        assert_eq!(d.stack, vec![2, 3]);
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

