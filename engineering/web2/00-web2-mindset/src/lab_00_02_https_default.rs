pub fn url_ok(scheme: &str) -> bool { scheme == "https" }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(url_ok("https"));} #[test] fn n(){assert!(!url_ok("http"));} }
