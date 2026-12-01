//! Lab 02-02 — Pattern match count
//!
//! **WHY:** Zero or many matches fail closed.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn unique_match(hits: usize) -> Result<(), &'static str> {
    match hits {
        0 => Err("none"),
        1 => Ok(()),
        _ => Err("ambiguous"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one() {
        assert!(unique_match(1).is_ok());
    }

    #[test]
    fn zero_many() {
        assert_eq!(unique_match(0), Err("none"));
        assert_eq!(unique_match(2), Err("ambiguous"));
    }
}
