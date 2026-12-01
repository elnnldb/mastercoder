pub fn default_unlocked()->bool{ true }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(default_unlocked());} }
