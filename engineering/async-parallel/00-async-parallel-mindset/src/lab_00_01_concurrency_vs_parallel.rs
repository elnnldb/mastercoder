//! Lab 00-01 — Concurrency vs parallelism
//!
//! **WHY:** Wrong model picks wrong runtime knobs.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkloadClass { Concurrent, Parallel, Mixed }

pub fn classify(await_points: u32, cpu_threads: u32) -> WorkloadClass {
    if await_points > 0 && cpu_threads <= 1 { return WorkloadClass::Concurrent; }
    if await_points == 0 && cpu_threads > 1 { return WorkloadClass::Parallel; }
    WorkloadClass::Mixed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent() { assert_eq!(classify(5, 1), WorkloadClass::Concurrent); }

    #[test]
    fn parallel() { assert_eq!(classify(0, 8), WorkloadClass::Parallel); }

    #[test]
    fn mixed_default() { assert_eq!(classify(2, 4), WorkloadClass::Mixed); }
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

