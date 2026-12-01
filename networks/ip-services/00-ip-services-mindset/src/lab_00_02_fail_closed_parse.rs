//! Lab 00-02 — Fail-closed parse defaults
//!
//! **WHY:** Truncated / oversize headers must reject, not invent fields.
//! **WORKED EXAMPLE:** ParseResult on length gates.
//! **HARD MODE:** Wipe; rebuild fail-closed helpers.
//! DEFENSIVE — no attack recipes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseResult {
    Ok,
    Truncated,
    Oversize,
    Invalid,
}

pub fn check_header_len(have: usize, need: usize, max: usize) -> ParseResult {
    if have < need {
        return ParseResult::Truncated;
    }
    if have > max {
        return ParseResult::Oversize;
    }
    ParseResult::Ok
}

pub fn accept_count(count: u16, max: u16) -> ParseResult {
    if count > max {
        ParseResult::Oversize
    } else {
        ParseResult::Ok
    }
}

pub fn fail_closed(r: ParseResult) -> bool {
    r == ParseResult::Ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncated_rejects() {
        assert_eq!(check_header_len(8, 12, 512), ParseResult::Truncated);
        assert!(!fail_closed(ParseResult::Truncated));
    }

    #[test]
    fn oversize_count_rejects() {
        assert_eq!(accept_count(5000, 64), ParseResult::Oversize);
        assert!(fail_closed(accept_count(1, 64)));
    }

    #[test]
    fn ok_when_in_bounds() {
        assert_eq!(check_header_len(12, 12, 512), ParseResult::Ok);
    }
}
