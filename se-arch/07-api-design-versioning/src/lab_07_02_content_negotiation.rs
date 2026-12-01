//! Lab 07-02 — Content negotiation sketch
//!
//! **WHY:** Clients declare Accept; servers pick the best supported representation.
//! **WORKED EXAMPLE:** prefer application/json over text/plain.
//! **HARD MODE:** blank and rebuild.

pub const SUPPORTED: &[&str] = &["application/json", "application/xml", "text/plain"];

pub fn parse_accept(header: &str) -> Vec<(String, f64)> {
    let mut parts = Vec::new();
    for raw in header.split(',') {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        if let Some((typ, q)) = raw.split_once(";q=") {
            let qv: f64 = q.parse().unwrap_or(0.0);
            parts.push((typ.trim().to_ascii_lowercase(), qv));
        } else {
            parts.push((raw.to_ascii_lowercase(), 1.0));
        }
    }
    parts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    parts
}

pub fn negotiate(accept: &str) -> Option<&'static str> {
    for (typ, q) in parse_accept(accept) {
        if q <= 0.0 {
            continue;
        }
        if typ == "*/*" {
            return Some(SUPPORTED[0]);
        }
        if let Some(s) = SUPPORTED.iter().find(|s| **s == typ) {
            return Some(*s);
        }
        if let Some(prefix) = typ.strip_suffix("/*") {
            let pref = format!("{prefix}/");
            if let Some(s) = SUPPORTED.iter().find(|s| s.starts_with(&pref)) {
                return Some(*s);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefer_json() {
        assert_eq!(negotiate("text/plain;q=0.5, application/json"), Some("application/json"));
    }

    #[test]
    fn star() {
        assert_eq!(negotiate("*/*"), Some("application/json"));
    }

    #[test]
    fn none() {
        assert_eq!(negotiate("image/png"), None);
    }
}
