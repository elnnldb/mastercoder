//! Lab 08-01 — Watermark breach
//!
//! **WHY:** Silent RSS growth violates error budgets.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn breach(current_mb: u64, watermark_mb: u64, min_samples: u32, samples: u32) -> bool {
    samples >= min_samples && current_mb > watermark_mb
}

pub fn severity(current: u64, watermark: u64) -> &'static str {
    if current <= watermark { "ok" }
    else if current <= watermark.saturating_mul(2) { "warn" }
    else { "page" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_min_samples() {
        assert!(!breach(200, 100, 3, 2));
        assert!(breach(200, 100, 3, 3));
    }

    #[test]
    fn severity_levels() {
        assert_eq!(severity(90, 100), "ok");
        assert_eq!(severity(150, 100), "warn");
        assert_eq!(severity(250, 100), "page");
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

