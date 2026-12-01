pub fn is_digest_ref(r: &str) -> bool {
    match r.split_once("@sha256:") {
        Some((_, h)) => h.len() >= 64 && h.chars().all(|c| c.is_ascii_hexdigit()),
        None => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() {
        let h = "a".repeat(64);
        assert!(is_digest_ref(&format!("alpine@sha256:{h}")));
    }
    #[test]
    fn n() { assert!(!is_digest_ref("alpine:latest")); }
}
