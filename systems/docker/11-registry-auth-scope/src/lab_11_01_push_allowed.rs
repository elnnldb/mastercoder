pub fn push_allowed(scopes: &[&str], repo: &str) -> bool {
    scopes.iter().any(|s| {
        let parts: Vec<_> = s.split(':').collect();
        parts.len() >= 3
            && parts[0] == "repository"
            && parts[1] == repo
            && parts[2].split(',').any(|a| a == "push")
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(push_allowed(&["repository:app:pull,push"], "app")); }
    #[test]
    fn n() { assert!(!push_allowed(&["repository:app:pull"], "app")); }
}
