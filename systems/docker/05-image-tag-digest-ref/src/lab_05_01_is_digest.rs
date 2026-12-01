//! Lab 05-01 — Image ref tag/digest pin
//! Failure modes: latest-when-pinned · bad-digest · empty-name

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRef { pub name: String, pub tag: Option<String>, pub digest: Option<String> }

pub fn parse_ref(s: &str) -> Result<ImageRef, &'static str> {
    let s = s.trim();
    if s.is_empty() { return Err("empty-name"); }
    let (left, digest) = if let Some((l, d)) = s.split_once('@') {
        if !d.starts_with("sha256:") || d.len() != "sha256:".len() + 64 { return Err("bad-digest"); }
        if !d[7..].chars().all(|c| c.is_ascii_hexdigit()) { return Err("bad-digest"); }
        (l, Some(d.to_string()))
    } else { (s, None) };
    let (name, tag) = if let Some((n, t)) = left.split_once(':') {
        if n.is_empty() || t.is_empty() { return Err("empty-name"); }
        (n.to_string(), Some(t.to_string()))
    } else { (left.to_string(), None) };
    Ok(ImageRef { name, tag, digest })
}

pub fn pin_ok(r: &ImageRef, require_digest: bool) -> Result<(), &'static str> {
    if require_digest && r.tag.as_deref() == Some("latest") && r.digest.is_none() {
        return Err("latest-when-pinned");
    }
    if require_digest && r.digest.is_none() {
        return Err("digest-required");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_digest() {
        let d = "sha256:".to_string() + &"ab".repeat(32);
        let r = parse_ref(&format!("repo/app:1.2@{d}")).unwrap();
        assert!(pin_ok(&r, true).is_ok());
    }
    #[test]
    fn latest_closed() {
        let r = parse_ref("app:latest").unwrap();
        assert_eq!(pin_ok(&r, true), Err("latest-when-pinned"));
        assert_eq!(parse_ref("app@sha256:dead"), Err("bad-digest"));
    }
}
