pub fn scale(x:f64, minv:f64, maxv:f64) -> Option<f64> { if maxv==minv {None} else {Some((x-minv)/(maxv-minv))} }
#[cfg(test)] mod tests { use super::*; #[test] fn s(){assert_eq!(scale(5.0,0.0,10.0), Some(0.5));} }
