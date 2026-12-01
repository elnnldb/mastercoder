pub fn accuracy(tp:u64,tn:u64,fp:u64,fn_:u64) -> Option<f64> { let tot=tp+tn+fp+fn_; if tot==0 {None} else {Some((tp+tn) as f64 / tot as f64)} }
#[cfg(test)] mod tests { use super::*; #[test] fn a(){assert_eq!(accuracy(4,3,1,2), Some(0.7));} }
