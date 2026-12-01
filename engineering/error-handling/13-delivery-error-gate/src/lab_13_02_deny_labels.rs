//! Lab 13-02 — Deny unknown error policy labels
//!
//! **WHY:** Typo'd policy knobs silently disable protection.
//! **WORKED EXAMPLE:** Allowlist labels + score combine with caps.
//! **HARD MODE:** Unknown/empty fail closed.
//!
//! Failure modes: unknown-label · score-over-cap · empty-label

pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "typed" => Ok("typed"),
        "redact" => Ok("redact"),
        "retry" => Ok("retry"),
        "breaker" => Ok("breaker"),
        "envelope" => Ok("envelope"),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(parts: &[u32], cap: u32) -> Result<u32, &'static str> {
    if parts.is_empty() {
        return Err("empty-parts");
    }
    if cap == 0 {
        return Err("zero-cap");
    }
    let mut sum = 0u32;
    for p in parts {
        if *p > cap {
            return Err("component-over-cap");
        }
        sum = sum.saturating_add(*p);
        if sum > cap {
            return Err("sum-over-cap");
        }
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist() {
        assert_eq!(reject_unknown_label("redact").unwrap(), "redact");
        assert_eq!(reject_unknown_label("nope"), Err("unknown-label"));
        assert_eq!(reject_unknown_label(""), Err("empty-label"));
    }

    #[test]
    fn scores() {
        assert_eq!(combine_scores(&[10, 20], 100).unwrap(), 30);
        assert_eq!(combine_scores(&[60, 60], 100), Err("sum-over-cap"));
        assert_eq!(combine_scores(&[101], 100), Err("component-over-cap"));
    }
}
