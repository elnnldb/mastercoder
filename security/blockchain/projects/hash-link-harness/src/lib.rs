pub fn linked(prev:&str, header_prev:&str)->bool{ prev==header_prev }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(linked("a","a"));} #[test] fn n(){assert!(!linked("a","b"));} }
