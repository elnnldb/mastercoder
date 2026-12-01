pub fn section_ok(raw:u32, max:u32)->bool{raw>0 && raw<=max}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(section_ok(100,1000));} #[test] fn n(){assert!(!section_ok(5000,1000));} }
