pub fn pull_ok(scopes: &[&str], repo: &str) -> bool {
    scopes
        .iter()
        .any(|s| s.starts_with(&format!("repository:{repo}:")) && s.contains("pull"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(pull_ok(&["repository:app:pull"], "app")); }
    #[test]
    fn n() { assert!(!pull_ok(&["repository:other:pull"], "app")); }
}
