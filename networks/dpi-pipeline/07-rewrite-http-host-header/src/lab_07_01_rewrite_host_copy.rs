//! Lab 07-01 — Rewrite Host on copy
//!
//! **WHY:** Rewrite stage owns a copy; capture buffer stays pristine.
//! **WORKED EXAMPLE:** Replace Host header value in a copied request.
//! **HARD MODE:** Wipe; rebuild `rewrite_host`.
//! AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RewriteError {
    NoHost,
}

pub fn rewrite_host(request: &str, new_host: &str) -> Result<String, RewriteError> {
    let mut out = String::new();
    let mut found = false;
    for (i, line) in request.split_inclusive('\n').enumerate() {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if i > 0 && trimmed.to_ascii_lowercase().starts_with("host:") {
            let ending = if line.ends_with("\r\n") {
                "\r\n"
            } else if line.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            out.push_str("Host: ");
            out.push_str(new_host);
            out.push_str(ending);
            found = true;
        } else {
            out.push_str(line);
        }
    }
    if !found {
        return Err(RewriteError::NoHost);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_copy_only() {
        let orig = "GET / HTTP/1.1\r\nHost: old.example\r\n\r\n";
        let new = rewrite_host(orig, "new.example").unwrap();
        assert!(new.contains("Host: new.example"));
        assert!(orig.contains("Host: old.example"));
        assert!(!orig.contains("new.example"));
    }
}
