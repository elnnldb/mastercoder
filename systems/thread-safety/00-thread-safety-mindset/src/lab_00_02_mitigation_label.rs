//! Lab 00-02 — Mitigation label
//!
//! **WHY:** Wrong mitigation wastes latency or hides bugs.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn mitigation(h: crate::lab_00_01_data_race_vs_race::HazardClass) -> &'static str {
    use crate::lab_00_01_data_race_vs_race::HazardClass;
    match h {
        HazardClass::DataRace => "sync-with-mutex-or-atomics",
        HazardClass::RaceCondition => "define-invariants-and-ordering",
        HazardClass::Safe => "none",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_00_01_data_race_vs_race::HazardClass;

    #[test]
    fn labels() {
        assert_eq!(mitigation(HazardClass::DataRace), "sync-with-mutex-or-atomics");
        assert_eq!(mitigation(HazardClass::Safe), "none");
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

