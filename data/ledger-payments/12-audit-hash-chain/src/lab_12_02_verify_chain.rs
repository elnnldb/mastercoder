//! Lab 12-02 — verify chain
pub fn verify(prev: &str, payload: &str, expected: &str) -> bool {
    format!("{prev}|{payload}") == expected
}
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(verify("a","b","a|b"));} #[test] fn bad(){assert!(!verify("a","b","x"));} }
