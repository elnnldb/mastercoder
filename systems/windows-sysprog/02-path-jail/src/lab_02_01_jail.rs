pub fn jailed(root:&str, path:&str)->bool{ path.starts_with(root) && !path[root.len()..].contains("..") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(jailed("/app","/app/x"));} #[test] fn n(){assert!(!jailed("/app","/app/../etc"));} }
