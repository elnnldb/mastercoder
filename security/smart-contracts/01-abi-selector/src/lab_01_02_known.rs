pub fn known(sel:[u8;4], allow:&[[u8;4]])->bool{ allow.iter().any(|a| *a==sel) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(known([1,2,3,4], &[[1,2,3,4]]));} }
