//! Lab 06-02 — Bounded queue metrics
//!
//! **WHY:** Autoscalers need depth not guesses.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


use crate::lab_06_01_bounded_push::BoundedQueue;

pub fn utilization<T>(q: &BoundedQueue<T>) -> u32 {
    if q.buf.is_empty() { return 100; }
    ((q.len as u64 * 100) / q.buf.len() as u64) as u32
}

pub fn is_full<T>(q: &BoundedQueue<T>) -> bool { q.len == q.buf.len() }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_06_01_bounded_push::BoundedQueue;

    #[test]
    fn metrics() {
        let mut q = BoundedQueue::new(4);
        q.push(1).unwrap();
        assert_eq!(utilization(&q), 25);
        assert!(!is_full(&q));
        q.push(2).unwrap();
        q.push(3).unwrap();
        q.push(4).unwrap();
        assert!(is_full(&q));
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

