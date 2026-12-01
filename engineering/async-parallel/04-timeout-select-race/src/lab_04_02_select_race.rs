//! Lab 04-02 — Select race label
//!
//! **WHY:** Document which branch won for triage.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectArm { Left, Right, Timeout }

pub fn arm_from_ms(left_ms: u64, right_ms: u64) -> SelectArm {
    if left_ms < right_ms { SelectArm::Left }
    else if right_ms < left_ms { SelectArm::Right }
    else { SelectArm::Timeout }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_faster() { assert_eq!(arm_from_ms(1, 5), SelectArm::Left); }

    #[test]
    fn tie_timeout() { assert_eq!(arm_from_ms(3, 3), SelectArm::Timeout); }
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

