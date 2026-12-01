//! Lab 00-01 — Data race vs race condition
//!
//! **WHY:** Conflating terms ships the wrong fixes.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HazardClass { DataRace, RaceCondition, Safe }

pub fn classify(concurrent_unsync: bool, outcome_depends_on_order: bool) -> HazardClass {
    if concurrent_unsync { return HazardClass::DataRace; }
    if outcome_depends_on_order { return HazardClass::RaceCondition; }
    HazardClass::Safe
}

pub fn needs_atomics(h: HazardClass) -> bool {
    matches!(h, HazardClass::DataRace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_race() {
        assert_eq!(classify(true, false), HazardClass::DataRace);
        assert!(needs_atomics(HazardClass::DataRace));
    }

    #[test]
    fn race_condition() {
        assert_eq!(classify(false, true), HazardClass::RaceCondition);
        assert!(!needs_atomics(HazardClass::RaceCondition));
    }

    #[test]
    fn safe() { assert_eq!(classify(false, false), HazardClass::Safe); }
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

