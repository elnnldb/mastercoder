pub fn selector(calldata:&[u8])->Option<[u8;4]>{
  if calldata.len()<4 {None} else { let mut s=[0u8;4]; s.copy_from_slice(&calldata[..4]); Some(s)}
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_eq!(selector(&[1,2,3,4,5]), Some([1,2,3,4]));} #[test] fn n(){assert!(selector(&[1,2]).is_none());} }
