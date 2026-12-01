pub fn precision(tp:f64,fp:f64) -> Option<f64> { let d=tp+fp; if d==0.0 {None} else {Some(tp/d)} }
#[cfg(test)] mod tests { use super::*; #[test] fn p(){assert_eq!(precision(3.0,1.0), Some(0.75));} }
