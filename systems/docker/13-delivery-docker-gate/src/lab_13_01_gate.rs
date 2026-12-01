//! Lab 13-01 — gate
//!
//! **WHY:** container image/runtime policy delivery gate
//! **HARD MODE:** Wipe; rebuild.
//!
//! Failure modes: partial-flags · unknown-label · empty-label

#[derive(Debug, Clone, Copy, Default)]
pub struct Flags {
    pub typed: bool,
    pub budget: bool,
    pub redact: bool,
    pub strict: bool,
}

pub fn gate(f: Flags) -> bool {
    f.typed && f.budget && f.redact && f.strict
}

pub fn missing(f: Flags) -> Vec<&'static str> {
    let mut m = Vec::new();
    if !f.typed { m.push("typed"); }
    if !f.budget { m.push("budget"); }
    if !f.redact { m.push("redact"); }
    if !f.strict { m.push("strict"); }
    m
}

pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "ok" | "deny" | "strict" | "audit" => Ok(match label {
            "ok" => "ok",
            "deny" => "deny",
            "strict" => "strict",
            _ => "audit",
        }),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(parts: &[u32], cap: u32) -> Result<u32, &'static str> {
    if parts.is_empty() { return Err("empty-parts"); }
    if cap == 0 { return Err("zero-cap"); }
    let mut sum = 0u32;
    for p in parts {
        if *p > cap { return Err("component-over-cap"); }
        sum = sum.saturating_add(*p);
        if sum > cap { return Err("sum-over-cap"); }
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_on() {
        let f = Flags { typed: true, budget: true, redact: true, strict: true };
        assert!(gate(f));
        assert!(missing(f).is_empty());
    }

    #[test]
    fn partial_and_labels() {
        let f = Flags { typed: false, budget: true, redact: true, strict: true };
        assert!(!gate(f));
        assert!(!missing(f).is_empty());
        assert_eq!(reject_unknown_label("nope"), Err("unknown-label"));
        assert_eq!(combine_scores(&[10, 20], 100).unwrap(), 30);
        assert_eq!(combine_scores(&[60, 60], 100), Err("sum-over-cap"));
    }
}
