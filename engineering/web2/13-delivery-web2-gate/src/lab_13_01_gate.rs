pub struct G{pub cookies:bool,pub csrf:bool,pub cors:bool,pub upload:bool}
pub fn release(g:G)->bool{g.cookies&&g.csrf&&g.cors&&g.upload}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(release(G{cookies:true,csrf:true,cors:true,upload:true}));} #[test] fn n(){assert!(!release(G{cookies:true,csrf:true,cors:true,upload:false}));} }
