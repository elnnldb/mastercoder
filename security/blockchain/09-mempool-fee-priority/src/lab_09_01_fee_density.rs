pub fn density(fee:u64, gas:u64)->Option<u64>{ if gas==0{None}else{Some(fee/gas)} }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_eq!(density(100,10), Some(10));} }
