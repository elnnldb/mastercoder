//! Lab 09-01 — NUMA node preference
//!
//! **WHY:** Remote allocations inflate tail latency.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy)]
pub struct NodeHint { pub preferred: u8, pub allowed: u8 }

pub fn pick_node(h: NodeHint, requested: u8) -> Result<u8, &'static str> {
    if requested == h.preferred { return Ok(requested); }
    if requested == h.allowed { return Ok(requested); }
    Err("remote-deny")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_ok() {
        let h = NodeHint { preferred: 0, allowed: 1 };
        assert_eq!(pick_node(h, 0).unwrap(), 0);
    }

    #[test]
    fn remote_fail_closed() {
        let h = NodeHint { preferred: 0, allowed: 1 };
        assert_eq!(pick_node(h, 2), Err("remote-deny"));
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

