pub fn pin(tag: Option<&str>, digest: Option<&str>) -> Option<String> {
    if let Some(d) = digest {
        if d.starts_with("sha256:") {
            return Some(d.into());
        }
    }
    tag.map(|t| t.into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digest_wins() {
        assert_eq!(pin(Some("latest"), Some("sha256:dead")), Some("sha256:dead".into()));
    }
    #[test]
    fn tag_fallback() {
        assert_eq!(pin(Some("v1"), None), Some("v1".into()));
    }
}
