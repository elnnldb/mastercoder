pub fn tip_extends(prev:&str, next_prev:&str)->bool{ prev==next_prev }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(tip_extends("a","a"));} }
