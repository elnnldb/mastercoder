pub fn prefer_digest(tag: Option<&str>, digest: Option<&str>) -> Option<String> {
    if let Some(d) = digest {
        if d.starts_with("sha256:") {
            return Some(d.to_string());
        }
    }
    tag.map(|t| t.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dig() {
        assert_eq!(
            prefer_digest(Some("latest"), Some("sha256:abc")),
            Some("sha256:abc".into())
        );
    }
    #[test]
    fn tag() {
        assert_eq!(prefer_digest(Some("latest"), None), Some("latest".into()));
    }
}
