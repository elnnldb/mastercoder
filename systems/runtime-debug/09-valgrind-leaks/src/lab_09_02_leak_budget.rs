//! Lab 09-02 — Leak byte budget gate for CI
//! Failure modes: over-budget · zero-budget · empty

pub fn leak_bytes(definite: u64, possible: u64, count_possible: bool) -> u64 {
    definite + if count_possible { possible } else { 0 }
}

pub fn within_budget(used: u64, budget: u64) -> Result<(), &'static str> {
    if budget == 0 { return Err("zero-budget"); }
    if used > budget { Err("over-budget") } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget() {
        assert_eq!(leak_bytes(10, 5, true), 15);
        assert!(within_budget(10, 20).is_ok());
        assert_eq!(within_budget(30, 20), Err("over-budget"));
    }
}


pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() { Err("empty") } else { Ok(s) }
}

pub fn clamp_u64(v: u64, max: u64) -> Result<u64, &'static str> {
    if max == 0 { return Err("zero-max"); }
    if v > max { Err("over-max") } else { Ok(v) }
}

#[cfg(test)]
mod hardened_extra {
    use super::*;
    #[test]
    fn empty_and_clamp() {
        assert_eq!(reject_empty(" "), Err("empty"));
        assert_eq!(clamp_u64(9, 5), Err("over-max"));
        assert_eq!(clamp_u64(3, 5).unwrap(), 3);
    }
}

