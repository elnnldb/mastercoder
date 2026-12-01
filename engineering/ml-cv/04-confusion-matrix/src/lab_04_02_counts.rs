pub fn total(tp:u64,tn:u64,fp:u64,fn_:u64) -> u64 { tp+tn+fp+fn_ }
#[cfg(test)] mod tests { use super::*; #[test] fn x(){assert_eq!(total(1,1,1,1),4);} }
