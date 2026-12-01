pub fn conv_at(x:&[f64], k:&[f64], i:usize) -> Option<f64> { if i+k.len()>x.len(){return None;} Some(k.iter().zip(&x[i..i+k.len()]).map(|(a,b)| a*b).sum()) }
#[cfg(test)] mod tests { use super::*; #[test] fn c(){assert_eq!(conv_at(&[1.0,2.0,3.0],&[1.0,0.0],0), Some(1.0));} }
