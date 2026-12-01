pub fn call_ok(need:u64, remaining:u64, stipend:u64)->bool{ need<=stipend && need<=remaining }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(call_ok(10,100,50));} #[test] fn n(){assert!(!call_ok(60,100,50));} }
