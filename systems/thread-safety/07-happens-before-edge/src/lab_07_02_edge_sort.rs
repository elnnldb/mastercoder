//! Lab 07-02 — Sort edges by stamp
//!
//! **WHY:** Unordered logs confuse debug tooling.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn sort_edges(edges: &mut [crate::lab_07_01_record_edge::HbEdge]) {
    edges.sort_by_key(|e| e.stamp);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_07_01_record_edge::HbEdge;

    #[test]
    fn sorts() {
        let mut e = vec![HbEdge { from: 1, to: 2, stamp: 5 }, HbEdge { from: 2, to: 3, stamp: 2 }];
        sort_edges(&mut e);
        assert_eq!(e[0].stamp, 2);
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

