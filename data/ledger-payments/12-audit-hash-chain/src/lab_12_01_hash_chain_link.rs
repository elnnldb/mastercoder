//! Lab 12-01 — hash chain link
pub fn link(prev: &str, payload: &str) -> String { format!("{prev}|{payload}") }
#[cfg(test)]
mod tests { use super::*; #[test] fn l(){assert_eq!(link("a","b"), "a|b");} }
