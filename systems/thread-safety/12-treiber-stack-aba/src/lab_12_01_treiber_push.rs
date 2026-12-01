//! Lab 12-01 — Treiber push sketch
//!
//! **WHY:** Lock-free stacks need atomic head updates.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaggedPtr { pub index: u32, pub tag: u32 }

#[derive(Debug, Default)]
pub struct TreiberStack { pub head: Option<TaggedPtr> }

impl TreiberStack {
    pub fn push(&mut self, index: u32, tag: u32) -> Result<(), &'static str> {
        if self.head.map(|h| h.index == index && h.tag == tag).unwrap_or(false) {
            return Err("aba-suspect");
        }
        self.head = Some(TaggedPtr { index, tag });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushes() {
        let mut s = TreiberStack::default();
        assert!(s.push(1, 0).is_ok());
        assert_eq!(s.head.unwrap().index, 1);
    }

    #[test]
    fn aba_closed() {
        let mut s = TreiberStack::default();
        s.push(1, 1).unwrap();
        assert_eq!(s.push(1, 1), Err("aba-suspect"));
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

