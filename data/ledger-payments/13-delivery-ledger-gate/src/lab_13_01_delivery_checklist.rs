//! Lab 13-01 — delivery checklist
pub struct Gates { pub balanced: bool, pub idempotent: bool, pub recon_clean: bool }
pub fn release_ok(g: Gates) -> bool { g.balanced && g.idempotent && g.recon_clean }
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(release_ok(Gates{balanced:true,idempotent:true,recon_clean:true}));}
#[test] fn bad(){assert!(!release_ok(Gates{balanced:true,idempotent:true,recon_clean:false}));} }
