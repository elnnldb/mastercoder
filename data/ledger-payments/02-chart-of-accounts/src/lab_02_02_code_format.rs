//! Lab 02-02 — account code format validation
//!
//! **WHY:** Free-form codes invite collisions and injection into reports.
//! Enforce a narrow grammar: 4–6 ASCII digits, optional single letter suffix
//! for sub-accounts (e.g. `1000`, `1000A`).
//! **WORKED EXAMPLE:** `1000` and `2100B` ok; `10` too short; `ABCD` and
//! `1000-1` rejected.
//! **HARD MODE:** Wipe; rebuild `parse_account_code`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountCode {
    pub digits: String,
    pub suffix: Option<char>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeErr {
    Empty,
    TooShort,
    TooLong,
    NonDigitBody,
    BadSuffix,
    LeadingZero,
}

pub fn parse_account_code(raw: &str) -> Result<AccountCode, CodeErr> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(CodeErr::Empty);
    }
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return Err(CodeErr::NonDigitBody);
    }
    if i < 4 {
        return Err(CodeErr::TooShort);
    }
    if i > 6 {
        return Err(CodeErr::TooLong);
    }
    let digits = &s[..i];
    if digits.starts_with('0') {
        return Err(CodeErr::LeadingZero);
    }
    let suffix = if i < bytes.len() {
        if bytes.len() - i != 1 {
            return Err(CodeErr::BadSuffix);
        }
        let ch = s.chars().nth(i).unwrap();
        if !ch.is_ascii_uppercase() {
            return Err(CodeErr::BadSuffix);
        }
        Some(ch)
    } else {
        None
    };
    // ensure no trailing junk already handled by suffix length
    Ok(AccountCode {
        digits: digits.to_string(),
        suffix,
    })
}

pub fn code_is_valid(raw: &str) -> bool {
    parse_account_code(raw).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plain_and_suffix() {
        let c = parse_account_code("1000").unwrap();
        assert_eq!(c.digits, "1000");
        assert_eq!(c.suffix, None);
        let c2 = parse_account_code("2100B").unwrap();
        assert_eq!(c2.digits, "2100");
        assert_eq!(c2.suffix, Some('B'));
        assert!(code_is_valid("999999"));
    }

    #[test]
    fn rejects_malformed() {
        assert!(matches!(parse_account_code("10"), Err(CodeErr::TooShort)));
        assert!(matches!(
            parse_account_code("ABCD"),
            Err(CodeErr::NonDigitBody)
        ));
        assert!(matches!(
            parse_account_code("1000-1"),
            Err(CodeErr::BadSuffix)
        ));
        assert!(matches!(
            parse_account_code("0123"),
            Err(CodeErr::LeadingZero)
        ));
        assert!(matches!(parse_account_code(""), Err(CodeErr::Empty)));
    }
}
