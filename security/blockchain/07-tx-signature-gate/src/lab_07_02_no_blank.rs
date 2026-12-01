pub fn sig_present(s:&str)->bool{ !s.is_empty() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(sig_present("ab"));} }
