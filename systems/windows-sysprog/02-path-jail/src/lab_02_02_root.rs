pub fn root_ok(r:&str)->bool{!r.is_empty()}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(root_ok("C:/app"));} }
