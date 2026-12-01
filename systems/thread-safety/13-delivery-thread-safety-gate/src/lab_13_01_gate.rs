//! Lab 13-01 — Thread-safety delivery gate
//!
//! **WHY:** Shipping races recreates heisenbugs.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, Default)]
pub struct ThreadShipFlags {
    pub lock_order: bool,
    pub hb_logging: bool,
    pub cancel_path: bool,
    pub barrier_tests: bool,
    pub queue_bounds: bool,
}

pub fn gate(f: ThreadShipFlags) -> bool {
    f.lock_order && f.hb_logging && f.cancel_path && f.barrier_tests && f.queue_bounds
}

pub fn ready_count(f: ThreadShipFlags) -> u8 {
    [f.lock_order, f.hb_logging, f.cancel_path, f.barrier_tests, f.queue_bounds]
        .into_iter().filter(|b| *b).count() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_on() {
        let f = ThreadShipFlags { lock_order: true, hb_logging: true, cancel_path: true, barrier_tests: true, queue_bounds: true };
        assert!(gate(f));
    }

    #[test]
    fn partial_off() {
        let f = ThreadShipFlags { lock_order: true, hb_logging: false, cancel_path: true, barrier_tests: true, queue_bounds: true };
        assert!(!gate(f));
        assert_eq!(ready_count(f), 4);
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

