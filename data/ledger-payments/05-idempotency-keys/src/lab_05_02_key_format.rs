//! Lab 05-02 — idempotency key format
//!
//! **WHY:** Keys must be URL-safe, bounded length, and free of whitespace so
//! they can ride in headers without ambiguity. Reject empty, too-long, and
//! control characters fail-closed.
//! **WORKED EXAMPLE:** `req_abc-123` ok; `""` empty; key with space rejected;
//! >128 chars rejected.
//! **HARD MODE:** Wipe; rebuild `validate_idem_key`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdemKey {
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyFmtErr {
    Empty,
    TooLong { len: usize },
    InvalidChar(char),
    LeadingTrailingSpace,
}

const MAX_LEN: usize = 128;

pub fn validate_idem_key(raw: &str) -> Result<IdemKey, KeyFmtErr> {
    if raw != raw.trim() {
        return Err(KeyFmtErr::LeadingTrailingSpace);
    }
    if raw.is_empty() {
        return Err(KeyFmtErr::Empty);
    }
    if raw.len() > MAX_LEN {
        return Err(KeyFmtErr::TooLong { len: raw.len() });
    }
    for ch in raw.chars() {
        let ok = ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':');
        if !ok {
            return Err(KeyFmtErr::InvalidChar(ch));
        }
    }
    Ok(IdemKey {
        value: raw.to_string(),
    })
}

pub fn keys_equal(a: &str, b: &str) -> Result<bool, KeyFmtErr> {
    let ka = validate_idem_key(a)?;
    let kb = validate_idem_key(b)?;
    Ok(ka.value == kb.value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_url_safe_keys() {
        let k = validate_idem_key("req_abc-123:v1").unwrap();
        assert_eq!(k.value, "req_abc-123:v1");
        assert!(keys_equal("a.b", "a.b").unwrap());
        assert!(!keys_equal("a", "b").unwrap());
    }

    #[test]
    fn rejects_empty_space_and_long() {
        assert_eq!(validate_idem_key(""), Err(KeyFmtErr::Empty));
        assert!(matches!(
            validate_idem_key("has space"),
            Err(KeyFmtErr::InvalidChar(' '))
        ));
        assert!(matches!(
            validate_idem_key(" leading"),
            Err(KeyFmtErr::LeadingTrailingSpace)
        ));
        let long = "x".repeat(MAX_LEN + 1);
        assert!(matches!(
            validate_idem_key(&long),
            Err(KeyFmtErr::TooLong { .. })
        ));
    }
}
