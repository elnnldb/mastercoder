//! Lab 03-01 — IMAP FETCH items sketch
//!
//! **WHY:** Clients request UID/FLAGS/BODY[] item sets (RFC 3501).
//! **WORKED EXAMPLE:** Parse "(FLAGS UID)" item list; reject empty.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchItem {
    Flags,
    Uid,
    Envelope,
    Body,
    Rfc822Size,
}

pub fn parse_fetch_items(s: &str) -> Option<Vec<FetchItem>> {
    let s = s.trim();
    let inner = s.strip_prefix('(')?.strip_suffix(')')?;
    if inner.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for tok in inner.split_whitespace() {
        let item = match tok {
            "FLAGS" => FetchItem::Flags,
            "UID" => FetchItem::Uid,
            "ENVELOPE" => FetchItem::Envelope,
            "BODY" | "BODY[]" => FetchItem::Body,
            "RFC822.SIZE" => FetchItem::Rfc822Size,
            _ => return None,
        };
        out.push(item);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_set() {
        let items = parse_fetch_items("(FLAGS UID RFC822.SIZE)").unwrap();
        assert_eq!(
            items,
            vec![FetchItem::Flags, FetchItem::Uid, FetchItem::Rfc822Size]
        );
    }

    #[test]
    fn rejects_unknown_or_empty() {
        assert!(parse_fetch_items("()").is_none());
        assert!(parse_fetch_items("(NOPE)").is_none());
        assert!(parse_fetch_items("FLAGS UID").is_none());
    }
}
