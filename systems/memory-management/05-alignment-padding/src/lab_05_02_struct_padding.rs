//! Lab 05-02 — Struct padding calculator
//!
//! **WHY:** Hidden padding breaks wire-format assumptions.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn padded_size(fields: &[u32], align: u32) -> Result<u32, &'static str> {
    if align == 0 || !align.is_power_of_two() { return Err("bad-align"); }
    let mut size = 0u32;
    for &f in fields {
        let start = (size + align - 1) & !(align - 1);
        size = start.saturating_add(f);
    }
  let end = (size + align - 1) & !(align - 1);
  Ok(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_fields() {
        assert_eq!(padded_size(&[1, 4, 1], 4).unwrap(), 12);
    }

    #[test]
    fn bad_align_closed() {
        assert_eq!(padded_size(&[1], 0), Err("bad-align"));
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

