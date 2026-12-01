pub fn children_stale(changed_idx: usize, layer_count: usize) -> bool {
    changed_idx < layer_count
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(children_stale(1, 4)); }
    #[test]
    fn edge() { assert!(!children_stale(4, 4)); }
}
