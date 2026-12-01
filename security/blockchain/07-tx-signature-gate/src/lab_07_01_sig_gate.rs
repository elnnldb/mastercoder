pub fn accept(sig_ok:bool, from_match:bool)->bool{ sig_ok && from_match }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(accept(true,true));} #[test] fn n(){assert!(!accept(true,false));} }
