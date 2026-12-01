pub fn linked(prev_hash:&str, header_prev:&str)->bool{ prev_hash==header_prev }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(linked("x","x"));} #[test] fn n(){assert!(!linked("x","y"));} }
