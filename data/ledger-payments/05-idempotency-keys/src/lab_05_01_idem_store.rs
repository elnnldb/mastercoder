//! Lab 05-01 — idempotency store
use std::collections::HashSet;
pub fn accept(seen: &mut HashSet<String>, key: &str) -> bool {
    if key.is_empty() { return false; }
    seen.insert(key.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn once() {
        let mut s=HashSet::new();
        assert!(accept(&mut s,"k"));
        assert!(!accept(&mut s,"k"));
    }
}
