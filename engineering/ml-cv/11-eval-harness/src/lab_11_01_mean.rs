pub fn mean(xs:&[f64]) -> Option<f64> { if xs.is_empty(){None} else {Some(xs.iter().sum::<f64>()/xs.len() as f64)} }
#[cfg(test)] mod tests { use super::*; #[test] fn m(){assert_eq!(mean(&[1.0,3.0]), Some(2.0));} }
