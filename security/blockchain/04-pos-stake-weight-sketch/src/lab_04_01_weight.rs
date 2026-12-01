pub fn weight(stake:u64)->u64{ stake }
pub fn pick(weights:&[u64], roll:u64)->Option<usize>{
  let sum:u64=weights.iter().sum(); if sum==0{return None;} let mut acc=0u64; let r=roll%sum;
  for (i,w) in weights.iter().enumerate(){ acc+=*w; if r<acc {return Some(i);} } None
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_eq!(pick(&[1,9],0), Some(0));} }
