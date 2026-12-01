//! Lab 13-01 — Memory delivery gate
//!
//! **WHY:** Shipping without memory policy recreates outages.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, Default)]
pub struct MemShipFlags {
    pub leak_budget: bool,
    pub uaf_tags: bool,
    pub oom_policy: bool,
    pub huge_page_policy: bool,
    pub numa_hints: bool,
}

pub fn gate(f: MemShipFlags) -> bool {
    f.leak_budget && f.uaf_tags && f.oom_policy && f.huge_page_policy && f.numa_hints
}

pub fn ready_count(f: MemShipFlags) -> u8 {
    [f.leak_budget, f.uaf_tags, f.oom_policy, f.huge_page_policy, f.numa_hints]
        .into_iter().filter(|b| *b).count() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_green() {
        let f = MemShipFlags { leak_budget: true, uaf_tags: true, oom_policy: true, huge_page_policy: true, numa_hints: true };
        assert!(gate(f));
        assert_eq!(ready_count(f), 5);
    }

    #[test]
    fn missing_fails() {
        let f = MemShipFlags { leak_budget: true, uaf_tags: false, oom_policy: true, huge_page_policy: true, numa_hints: true };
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

