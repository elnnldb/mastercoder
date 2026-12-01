//! Lab 05-01 — Failing assertion mapping validate
//!
//! **WHY:** Map assertion failures to step lines.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub struct FailingAssertionMapGate {
    pub max_items: usize,
    pub strict: bool,
}

pub fn validate_batch(g: &FailingAssertionMapGate, items: &[&str]) -> Result<usize, &'static str> {
    if g.max_items == 0 {
        return Err("zero-cap");
    }
    if items.len() > g.max_items {
        return Err("too-many");
    }
    let mut ok = 0usize;
    for it in items {
        if it.is_empty() {
            if g.strict {
                return Err("empty-item");
            }
            continue;
        }
        if it.len() > 128 {
            return Err("item-too-long");
        }
        ok += 1;
    }
    if ok == 0 {
        return Err("no-valid");
    }
    Ok(ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_under_cap() {
        let g = FailingAssertionMapGate { max_items: 3, strict: true };
        assert_eq!(validate_batch(&g, &["a", "b"]).unwrap(), 2);
    }

    #[test]
    fn reject_overflow() {
        let g = FailingAssertionMapGate { max_items: 1, strict: true };
        assert_eq!(validate_batch(&g, &["a", "b"]), Err("too-many"));
    }

    #[test]
    fn strict_empty() {
        let g = FailingAssertionMapGate { max_items: 2, strict: true };
        assert_eq!(validate_batch(&g, &["", "x"]), Err("empty-item"));
    }
}
