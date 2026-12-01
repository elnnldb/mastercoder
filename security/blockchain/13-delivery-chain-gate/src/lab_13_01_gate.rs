pub struct G{pub linked:bool,pub merkle:bool,pub nonce_or_utxo:bool}
pub fn release(g:G)->bool{g.linked&&g.merkle&&g.nonce_or_utxo}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(release(G{linked:true,merkle:true,nonce_or_utxo:true}));} }
