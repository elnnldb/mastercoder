//! Lab 12-01 — Drain pending tasks
//!
//! **WHY:** Hard shutdown drops in-flight work.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn drain_step(pending: &mut u32) -> Result<(), &'static str> {
    if *pending == 0 { return Err("nothing-to-drain"); }
    *pending -= 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drains() {
        let mut p = 3;
        assert!(drain_step(&mut p).is_ok());
        assert_eq!(p, 2);
    }

    #[test]
    fn empty_closed() {
        let mut p = 0;
        assert_eq!(drain_step(&mut p), Err("nothing-to-drain"));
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

