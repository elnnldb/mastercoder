pub fn preflight_ok(method:&str, allowed_methods:&[&str])->bool{ allowed_methods.iter().any(|m| *m==method) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(preflight_ok("PUT",&["GET","PUT"]));} }
