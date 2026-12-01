//! Lab 11-01 — Ambiguous patterns detect
//!
//! **WHY:** Ambiguous glue must fail closed.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn detect_ambiguous(match_ids: &[u32]) -> Result<u32, &'static str> {
    if match_ids.is_empty() {
        return Err("none");
    }
    if match_ids.len() > 1 {
        return Err("ambiguous");
    }
    Ok(match_ids[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique() {
        assert_eq!(detect_ambiguous(&[7]).unwrap(), 7);
    }

    #[test]
    fn amb() {
        assert_eq!(detect_ambiguous(&[1, 2]), Err("ambiguous"));
    }
}
