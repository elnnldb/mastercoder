//! Lab 04-01
pub fn burn(errors: u64, total: u64) -> Option<f64> { if total==0 {None} else { Some(errors as f64 / total as f64) } }
#[cfg(test)] mod tests { use super::*; #[test] fn b(){assert!((burn(1,100).unwrap()-0.01).abs()<1e-9);} }
