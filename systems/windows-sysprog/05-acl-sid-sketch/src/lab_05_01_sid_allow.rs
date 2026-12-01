pub fn allowed(sid:&str, allow:&[&str])->bool{allow.contains(&sid)}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(allowed("S-1-5-32-544",&["S-1-5-32-544"]));} }
