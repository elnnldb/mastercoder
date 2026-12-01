//! Lab 00-02 — Runtime pick label
//!
//! **WHY:** Labels guide pool sizing.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn runtime_label(w: crate::lab_00_01_concurrency_vs_parallel::WorkloadClass) -> &'static str {
    use crate::lab_00_01_concurrency_vs_parallel::WorkloadClass;
    match w {
        WorkloadClass::Concurrent => "reactor-heavy",
        WorkloadClass::Parallel => "compute-pool",
        WorkloadClass::Mixed => "split-pools",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_00_01_concurrency_vs_parallel::WorkloadClass;

    #[test]
    fn labels() {
        assert_eq!(runtime_label(WorkloadClass::Parallel), "compute-pool");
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

