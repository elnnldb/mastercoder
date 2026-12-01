pub fn recall(tp:f64,fn_:f64) -> Option<f64> { let d=tp+fn_; if d==0.0 {None} else {Some(tp/d)} }
#[cfg(test)] mod tests { use super::*; #[test] fn r(){assert_eq!(recall(3.0,1.0), Some(0.75));} }
