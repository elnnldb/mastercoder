pub fn transfer(balances:&mut [u64], from:usize, to:usize, amount:u64)->bool{
  if from>=balances.len()||to>=balances.len()||from==to{return false;}
  if balances[from]<amount{return false;}
  balances[from]-=amount; balances[to]=balances[to].saturating_add(amount); true
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){ let mut b=[10,0]; assert!(transfer(&mut b,0,1,4)); assert_eq!(b,[6,4]); } #[test] fn n(){ let mut b=[1,0]; assert!(!transfer(&mut b,0,1,5)); } }
