//! Lab 01-01 — Parse Feature line
//!
//! **WHY:** Feature title must be first class.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn parse_feature_line(line: &str) -> Result<&str, &'static str> {
    let t = line.trim();
    if !t.starts_with("Feature:") {
        return Err("not-feature");
    }
    let title = t.trim_start_matches("Feature:").trim();
    if title.is_empty() {
        return Err("empty-title");
    }
    if title.len() > 120 {
        return Err("title-long");
    }
    Ok(title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok() {
        assert_eq!(parse_feature_line("Feature: Login").unwrap(), "Login");
    }

    #[test]
    fn bad_prefix() {
        assert_eq!(parse_feature_line("Scenario: x"), Err("not-feature"));
    }

    #[test]
    fn empty_title() {
        assert_eq!(parse_feature_line("Feature:"), Err("empty-title"));
    }
}
