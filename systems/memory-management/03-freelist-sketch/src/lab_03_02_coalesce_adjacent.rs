//! Lab 03-02 — Coalesce adjacent sketch
//!
//! **WHY:** Fragmentation without coalesce stalls allocators.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn sorted_coalesce(blocks: &mut Vec<(usize, usize)>) -> usize {
    blocks.sort_by_key(|b| b.0);
    if blocks.is_empty() { return 0; }
    let mut merged = vec![blocks[0]];
    for &(off, size) in blocks.iter().skip(1) {
        let last = merged.last_mut().unwrap();
        if last.0 + last.1 == off {
            last.1 += size;
        } else {
            merged.push((off, size));
        }
    }
    let n = merged.len();
    *blocks = merged;
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_touching() {
        let mut b = vec![(0, 16), (16, 16), (64, 8)];
        assert_eq!(sorted_coalesce(&mut b), 2);
        assert_eq!(b[0], (0, 32));
    }

    #[test]
    fn empty_ok() {
        let mut b: Vec<(usize, usize)> = vec![];
        assert_eq!(sorted_coalesce(&mut b), 0);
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

