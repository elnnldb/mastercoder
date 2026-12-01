pub struct G{pub auth:bool,pub reentrancy:bool,pub erc20:bool,pub proxy:bool}
pub fn release(g:G)->bool{g.auth&&g.reentrancy&&g.erc20&&g.proxy}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(release(G{auth:true,reentrancy:true,erc20:true,proxy:true}));} }
