//! Lab 10-01 — recon diff
pub fn diff(internal: i64, psp: i64) -> i64 { internal - psp }
#[cfg(test)]
mod tests { use super::*; #[test] fn d(){assert_eq!(diff(10,7),3);} }
