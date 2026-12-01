//! Lab 12-02 — Compact slide blocks
//!
//! **WHY:** Fragmented heaps need slide compaction sketch.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn compact_slide(blocks: &mut [(usize, usize)]) -> usize {
    blocks.sort_by_key(|b| b.0);
    let mut cursor = 0usize;
    let mut moves = 0usize;
    for b in blocks.iter_mut() {
        if b.0 != cursor {
            b.0 = cursor;
            moves += 1;
        }
        cursor = cursor.saturating_add(b.1);
    }
    moves
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slides_forward() {
        let mut b = vec![(10, 8), (30, 8)];
        assert_eq!(compact_slide(&mut b), 2);
        assert_eq!(b[0].0, 0);
        assert_eq!(b[1].0, 8);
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

