//! Lab 11-01 — OOM fail-closed try_alloc
//!
//! **WHY:** Infallible alloc hides production OOM.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn try_alloc(need: u64, avail: u64) -> Result<u64, &'static str> {
    if need == 0 { return Err("zero"); }
    if need > avail { return Err("oom"); }
    Ok(avail - need)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn succeeds() { assert_eq!(try_alloc(10, 100).unwrap(), 90); }

    #[test]
    fn oom_closed() { assert_eq!(try_alloc(200, 100), Err("oom")); }

    #[test]
    fn zero_closed() { assert_eq!(try_alloc(0, 10), Err("zero")); }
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

