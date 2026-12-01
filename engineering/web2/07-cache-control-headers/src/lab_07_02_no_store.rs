pub fn no_store(cc:&str)->bool{ cc.split(',').any(|p| p.trim()=="no-store") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(no_store("no-store"));} }
