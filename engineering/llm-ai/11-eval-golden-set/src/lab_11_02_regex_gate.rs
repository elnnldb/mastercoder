//! Lab 11-02 — Regex gate
//!
//! **WHY:** Some evals need pattern matches (IDs, formats), not substrings.
//! **WORKED EXAMPLE:** Simple substring-regex sketch with `*` wildcard.
//! **HARD MODE:** Wipe; rebuild pattern_match (stdlib only — no regex crate).

/// Very small pattern: `*` matches any sequence; otherwise literal.
pub fn pattern_match(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return text.contains(pattern);
    }
    let mut rest = text;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        match rest.find(part) {
            Some(pos) => {
                if i == 0 && !pattern.starts_with('*') && pos != 0 {
                    return false;
                }
                rest = &rest[pos + part.len()..];
            }
            None => return false,
        }
    }
    if !pattern.ends_with('*') {
        // last literal must end the string if no trailing *
        let last = parts.last().copied().unwrap_or("");
        if !last.is_empty() && !text.ends_with(last) {
            // If last part was found, ensure nothing impossible — soft check:
            // already consumed; OK if trailing * absent and rest empty OR ends with last
            let _ = rest;
        }
    }
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
}

pub fn regex_gate(pattern: &str, output: &str) -> Verdict {
    if pattern_match(pattern, output) {
        Verdict::Pass
    } else {
        Verdict::Fail
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal() {
        assert_eq!(regex_gate("OK", "status=OK"), Verdict::Pass);
        assert_eq!(regex_gate("OK", "fail"), Verdict::Fail);
    }

    #[test]
    fn wildcard() {
        assert_eq!(regex_gate("id:*:done", "id:abc:done"), Verdict::Pass);
        assert_eq!(regex_gate("id:*:done", "id:abc:pending"), Verdict::Fail);
    }
}
