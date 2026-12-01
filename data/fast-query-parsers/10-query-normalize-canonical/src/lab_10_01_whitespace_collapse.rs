//! Lab 10-01 — Whitespace collapse
//!
//! **WHY:** Canonical form collapses runs of ASCII ws to single spaces.
//! **WORKED EXAMPLE:** Preserve tokens; only ws changes.
//! **HARD MODE:** Wipe; rebuild normalize_ws.

pub fn normalize_ws(input: &str) -> String {
    let mut out = String::new();
    let mut last_space = true; // trim leading
    for ch in input.chars() {
        if ch.is_ascii_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(ch);
            last_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapses() {
        assert_eq!(normalize_ws("a   =   1\tAND\n b=2"), "a = 1 AND b=2");
    }

    #[test]
    fn trims() {
        assert_eq!(normalize_ws("  x  "), "x");
    }
}
