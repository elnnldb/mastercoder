pub fn backend_ok(name: &str) -> bool { name=="cpu" || name=="host" }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(backend_ok("cpu"));} }
