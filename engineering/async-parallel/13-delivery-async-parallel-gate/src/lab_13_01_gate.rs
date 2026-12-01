//! Lab 13-01 — Async-parallel delivery gate
//!
//! **WHY:** Shipping async without drain policy burns SLOs.
//! **WORKED EXAMPLE:** Host façade models executor policy — not unbounded spawn demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, Default)]
pub struct AsyncShipFlags {
    pub cancel_tokens: bool,
    pub timeouts: bool,
    pub nursery: bool,
    pub backpressure: bool,
    pub shutdown_drain: bool,
}

pub fn gate(f: AsyncShipFlags) -> bool {
    f.cancel_tokens && f.timeouts && f.nursery && f.backpressure && f.shutdown_drain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_on() {
        let f = AsyncShipFlags { cancel_tokens: true, timeouts: true, nursery: true, backpressure: true, shutdown_drain: true };
        assert!(gate(f));
    }

    #[test]
    fn missing() {
        let f = AsyncShipFlags { cancel_tokens: true, timeouts: false, nursery: true, backpressure: true, shutdown_drain: true };
        assert!(!gate(f));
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

