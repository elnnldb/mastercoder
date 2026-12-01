pub fn etag_ok(e:&str)->bool{ e.len()>=3 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(etag_ok("\"x\""));} }
