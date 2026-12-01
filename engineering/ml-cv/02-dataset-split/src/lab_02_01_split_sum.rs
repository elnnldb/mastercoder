pub fn split_ok(train:f64,val:f64,test:f64) -> bool { let s=train+val+test; (s-1.0).abs()<1e-9 && train>0.0 && val>=0.0 && test>0.0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(split_ok(0.8,0.1,0.1));} #[test] fn n(){assert!(!split_ok(0.9,0.1,0.1));} }
