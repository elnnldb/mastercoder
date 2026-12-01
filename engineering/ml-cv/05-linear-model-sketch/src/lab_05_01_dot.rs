pub fn score(w:&[f64], x:&[f64], b:f64) -> Option<f64> { if w.len()!=x.len(){return None;} Some(w.iter().zip(x).map(|(a,b)| a*b).sum::<f64>()+b) }
#[cfg(test)] mod tests { use super::*; #[test] fn s(){assert_eq!(score(&[1.0,2.0],&[3.0,4.0],1.0), Some(12.0));} }
