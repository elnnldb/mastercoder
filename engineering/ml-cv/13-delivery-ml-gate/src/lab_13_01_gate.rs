pub struct G{pub split:bool,pub metrics:bool,pub card:bool}
pub fn release(g:G)->bool{g.split&&g.metrics&&g.card}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(release(G{split:true,metrics:true,card:true}));} }
