//! Lab 09-02 — Pipeline chain gate
//!
//! **WHY:** All stages must have headroom to accept work.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn chain_ok(stages: &[crate::lab_09_01_stage_admit::Stage]) -> bool {
    !stages.is_empty() && stages.iter().all(|s| crate::lab_09_01_stage_admit::admit(*s).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_09_01_stage_admit::Stage;

    #[test]
    fn all_ok() {
        let s = vec![Stage { inflight: 0, cap: 2 }, Stage { inflight: 1, cap: 2 }];
        assert!(chain_ok(&s));
    }

    #[test]
    fn one_saturated() {
        let s = vec![Stage { inflight: 0, cap: 2 }, Stage { inflight: 2, cap: 2 }];
        assert!(!chain_ok(&s));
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

