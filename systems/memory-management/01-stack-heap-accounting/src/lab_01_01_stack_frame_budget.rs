//! Lab 01-01 — Stack frame budget
//!
//! **WHY:** Unbounded stack recursion OOMs the process.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn stack_bytes_for_frame(locals: u32, align: u32) -> Result<u32, &'static str> {
    if align == 0 || !align.is_power_of_two() { return Err("bad-align"); }
    let base = locals.saturating_mul(8);
    Ok((base + align - 1) & !(align - 1))
}

pub fn depth_ok(depth: u32, frame: u32, stack_limit: u32) -> bool {
    depth.saturating_mul(frame) <= stack_limit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align_rounds_up() { assert_eq!(stack_bytes_for_frame(3, 16).unwrap(), 32); }

    #[test]
    fn bad_align_closed() { assert_eq!(stack_bytes_for_frame(1, 0), Err("bad-align")); }

    #[test]
    fn depth_cap() {
        assert!(depth_ok(10, 4096, 65536));
        assert!(!depth_ok(100, 4096, 65536));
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

