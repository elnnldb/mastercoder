pub fn ok(root:&str, path:&str)->bool{ path.starts_with(root) && !path[root.len()..].contains("..") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(ok("/a","/a/b"));} #[test] fn n(){assert!(!ok("/a","/a/../x"));} }
