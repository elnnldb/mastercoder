//! Lab 09-02 — Remote penalty score
//!
//! **WHY:** Schedulers need numeric remote cost.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn remote_score(local: bool, bytes: u64) -> u64 {
    let factor = if local { 1 } else { 3 };
    bytes.saturating_mul(factor)
}

pub fn admit(score: u64, cap: u64) -> bool { score <= cap }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_higher() {
        assert!(remote_score(false, 10) > remote_score(true, 10));
    }

    #[test]
    fn cap_admits() {
        assert!(admit(remote_score(true, 10), 50));
        assert!(!admit(remote_score(false, 100), 50));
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

