//! Adversarial image digest pin policy.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    pub name: String,
    pub tag: Option<String>,
    pub digest: Option<String>,
}

pub fn parse(s: &str) -> Result<Ref, &'static str> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty");
    }
    let (left, digest) = match s.split_once('@') {
        Some((l, d)) => {
            if !d.starts_with("sha256:") || d.len() != 71 {
                return Err("bad-digest");
            }
            (l, Some(d.to_string()))
        }
        None => (s, None),
    };
    let (name, tag) = match left.split_once(':') {
        Some((n, t)) if !n.is_empty() && !t.is_empty() => (n.to_string(), Some(t.to_string())),
        None => (left.to_string(), None),
        _ => return Err("bad-name"),
    };
    Ok(Ref { name, tag, digest })
}

pub fn require_pin(r: &Ref) -> Result<(), &'static str> {
    if r.tag.as_deref() == Some("latest") && r.digest.is_none() {
        return Err("latest-unpinned");
    }
    if r.digest.is_none() {
        return Err("digest-required");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_ok() {
        let d = format!("sha256:{}", "ab".repeat(32));
        let r = parse(&format!("app:1.0@{d}")).unwrap();
        assert!(require_pin(&r).is_ok());
    }

    #[test]
    fn latest_closed() {
        assert_eq!(require_pin(&parse("app:latest").unwrap()), Err("latest-unpinned"));
        assert_eq!(parse("app@sha256:zz"), Err("bad-digest"));
    }
}
