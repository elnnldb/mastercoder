pub fn path_ok(path:&str)->bool{ path.starts_with('/') && !path.contains("..") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(path_ok("/app"));} #[test] fn n(){assert!(!path_ok("/../"));} }
