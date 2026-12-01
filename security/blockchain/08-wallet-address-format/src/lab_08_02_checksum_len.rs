pub fn len_ok(a:&str)->bool{ a.len()==42 || a.len()==40 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(len_ok(&"0x".chars().chain(std::iter::repeat('a').take(40)).collect::<String>()));} }
