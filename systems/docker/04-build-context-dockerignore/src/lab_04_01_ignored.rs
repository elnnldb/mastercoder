pub fn ignored(path: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|p| {
        if let Some(prefix) = p.strip_suffix('/') {
            path == prefix || path.starts_with(&format!("{prefix}/"))
        } else {
            path == *p || path.starts_with(&format!("{p}/"))
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(ignored(".git/objects/x", &[".git/"])); }
    #[test]
    fn n() { assert!(!ignored("src/main.rs", &[".git/"])); }
}
