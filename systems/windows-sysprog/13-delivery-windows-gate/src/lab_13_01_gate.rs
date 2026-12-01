pub struct G{pub handles:bool, pub jail:bool, pub acl:bool}
pub fn release(g:G)->bool{g.handles&&g.jail&&g.acl}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(release(G{handles:true,jail:true,acl:true}));} }
