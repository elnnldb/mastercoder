//! Lab 02-01 — Wait-for edge add
//!
//! **WHY:** Missing edges hide deadlock cycles.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Default)]
pub struct WaitGraph { pub edges: Vec<(u8, u8)> }

impl WaitGraph {
    pub fn add(&mut self, waiter: u8, holder: u8) -> Result<(), &'static str> {
        if waiter == holder { return Err("self-wait"); }
        self.edges.push((waiter, holder));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records() {
        let mut g = WaitGraph::default();
        assert!(g.add(1, 2).is_ok());
        assert_eq!(g.edges.len(), 1);
    }

    #[test]
    fn self_wait_closed() { assert_eq!(WaitGraph::default().add(1, 1), Err("self-wait")); }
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

