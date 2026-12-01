//! Lab 02-02 — Queue depth metric
//!
//! **WHY:** Schedulers need depth not vibes.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


use crate::lab_02_01_task_enqueue::TaskQueue;

pub fn depth(q: &TaskQueue) -> usize { q.ids.len() }

pub fn utilization_pct(q: &TaskQueue) -> u32 {
    if q.cap == 0 { return 100; }
    ((q.ids.len() as u64 * 100) / q.cap as u64) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_02_01_task_enqueue::TaskQueue;

    #[test]
    fn metrics() {
        let q = TaskQueue { ids: vec![1, 2], cap: 4 };
        assert_eq!(depth(&q), 2);
        assert_eq!(utilization_pct(&q), 50);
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

