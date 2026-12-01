pub fn not_modified(etag:&str, inm:&str)->bool{ etag==inm }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(not_modified("\"abc\"", "\"abc\""));} #[test] fn n(){assert!(!not_modified("\"a\"", "\"b\""));} }
