pub fn min_calldata(n_args:usize)->usize{ 4+n_args*32 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_eq!(min_calldata(2),68);} }
