pub fn select_final(stages: &[(&str, usize)], target: Option<&str>) -> Option<usize> {
    if let Some(t) = target {
        return stages.iter().find(|(n, _)| *n == t).map(|(_, i)| *i);
    }
    stages.last().map(|(_, i)| *i)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last() { assert_eq!(select_final(&[("b", 0), ("r", 1)], None), Some(1)); }
    #[test]
    fn named() { assert_eq!(select_final(&[("b", 0), ("r", 1)], Some("b")), Some(0)); }
}
