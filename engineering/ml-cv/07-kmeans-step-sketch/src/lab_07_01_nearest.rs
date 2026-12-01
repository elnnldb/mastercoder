pub fn nearest(x:f64, cents:&[f64]) -> Option<usize> { if cents.is_empty(){return None;} cents.iter().enumerate().min_by(|(_,a),(_,b)| (x-**a).abs().partial_cmp(&(x-**b).abs()).unwrap()).map(|(i,_)| i) }
#[cfg(test)] mod tests { use super::*; #[test] fn n(){assert_eq!(nearest(2.1,&[0.0,2.0,5.0]), Some(1));} }
