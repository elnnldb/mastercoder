pub fn arg_u256_word(calldata:&[u8], index:usize)->Option<[u8;32]>{
  let start=4+index*32; if calldata.len()<start+32 {return None;}
  let mut w=[0u8;32]; w.copy_from_slice(&calldata[start..start+32]); Some(w)
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){ let mut cd=vec![0u8;4+32]; cd[4+31]=7; assert_eq!(arg_u256_word(&cd,0).unwrap()[31],7); } }
