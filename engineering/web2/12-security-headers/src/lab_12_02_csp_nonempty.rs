pub fn csp_ok(v:&str)->bool{ !v.is_empty() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(csp_ok("default-src 'self'"));} }
