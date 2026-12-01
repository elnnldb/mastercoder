pub fn admin_ok(a:&str)->bool{ !a.is_empty() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(admin_ok("0xa"));} }
