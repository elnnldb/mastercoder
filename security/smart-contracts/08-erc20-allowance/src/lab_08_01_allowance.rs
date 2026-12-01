pub fn transfer_from(bal_from:&mut u64, bal_to:&mut u64, allowance:&mut u64, amount:u64)->bool{
  if *allowance<amount || *bal_from<amount {return false;}
  *allowance-=amount; *bal_from-=amount; *bal_to=*bal_to+amount; true
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){ let (mut a,mut b,mut al)=(10,0,5); assert!(transfer_from(&mut a,&mut b,&mut al,3)); assert_eq!((a,b,al),(7,3,2)); } }
