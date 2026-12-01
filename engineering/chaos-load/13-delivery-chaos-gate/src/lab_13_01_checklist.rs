//! Lab 13-01
pub struct G { pub load: bool, pub chaos: bool, pub abort: bool }
pub fn release(g: G) -> bool { g.load && g.chaos && g.abort }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(release(G{load:true,chaos:true,abort:true}));} }
