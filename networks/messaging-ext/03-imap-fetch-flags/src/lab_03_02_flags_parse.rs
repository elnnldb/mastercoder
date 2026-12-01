//! Lab 03-02 — IMAP FLAGS parse
//!
//! **WHY:** FLAGS atoms drive Seen/Answered/Deleted UX (RFC 3501).
//! **WORKED EXAMPLE:** Parse "(\\Seen \\Answered $Label)" list.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flag {
    Seen,
    Answered,
    Flagged,
    Deleted,
    Draft,
    Recent,
    Keyword(String),
}

pub fn parse_flags(s: &str) -> Option<Vec<Flag>> {
    let inner = s.trim().strip_prefix('(')?.strip_suffix(')')?;
    if inner.is_empty() {
        return Some(vec![]);
    }
    let mut out = Vec::new();
    for tok in inner.split_whitespace() {
        let f = match tok {
            "\\Seen" => Flag::Seen,
            "\\Answered" => Flag::Answered,
            "\\Flagged" => Flag::Flagged,
            "\\Deleted" => Flag::Deleted,
            "\\Draft" => Flag::Draft,
            "\\Recent" => Flag::Recent,
            k if k.starts_with('\\') => return None, // unknown system flag
            k => Flag::Keyword(k.to_string()),
        };
        out.push(f);
    }
    Some(out)
}

pub fn has_seen(flags: &[Flag]) -> bool {
    flags.iter().any(|f| matches!(f, Flag::Seen))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_system_and_keyword() {
        let flags = parse_flags("(\\Seen \\Answered $Label)").unwrap();
        assert!(has_seen(&flags));
        assert!(flags.contains(&Flag::Answered));
        assert!(flags.contains(&Flag::Keyword("$Label".into())));
    }

    #[test]
    fn empty_and_unknown_system() {
        assert_eq!(parse_flags("()"), Some(vec![]));
        assert!(parse_flags("(\\Nope)").is_none());
    }
}
