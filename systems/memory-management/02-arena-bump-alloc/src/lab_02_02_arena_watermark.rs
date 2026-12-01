//! Lab 02-02 — Arena watermark
//!
//! **WHY:** Arena without high-water hides leaks until OOM.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn high_water_pct(used: usize, cap: usize) -> u32 {
    if cap == 0 { return 100; }
    ((used as u64 * 100) / cap as u64).min(100) as u32
}

pub fn warn_at(water: u32, threshold: u32) -> bool { water >= threshold }
pub fn deny_alloc(water: u32, hard_stop: u32) -> bool { water >= hard_stop }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_math() {
        assert_eq!(high_water_pct(25, 100), 25);
        assert_eq!(high_water_pct(0, 0), 100);
    }

    #[test]
    fn warn_and_deny() {
        assert!(warn_at(90, 85));
        assert!(!warn_at(50, 85));
        assert!(deny_alloc(100, 95));
        assert!(!deny_alloc(80, 95));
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

