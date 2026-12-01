use std::collections::HashMap;
pub struct Sess { pub user: String, pub exp: u64 }
pub fn get<'a>(store: &'a HashMap<String, Sess>, sid: &str, now: u64) -> Option<&'a Sess> {
    store.get(sid).filter(|s| s.exp > now)
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){ let mut m=HashMap::new(); m.insert("a".into(), Sess{user:"u".into(), exp:10}); assert!(get(&m,"a",5).is_some()); } #[test] fn n(){ let mut m=HashMap::new(); m.insert("a".into(), Sess{user:"u".into(), exp:1}); assert!(get(&m,"a",5).is_none()); } }
