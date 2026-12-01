//! Lab 03-02 — detect gap
pub fn has_gap(ids: &[u64]) -> bool {
    if ids.is_empty() { return false; }
    for w in ids.windows(2) { if w[1] != w[0]+1 { return true; } }
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gap() { assert!(has_gap(&[1,2,4])); }
    #[test]
    fn cont() { assert!(!has_gap(&[1,2,3])); }
}
