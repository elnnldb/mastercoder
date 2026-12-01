//! Fail-closed SQL ident/literal allow gates (defensive).

pub fn safe_ident(s: &str) -> Result<&str, &'static str> {
    if s.is_empty() {
        return Err("empty");
    }
    if !s.chars().next().unwrap().is_ascii_alphabetic() {
        return Err("bad-start");
    }
    if !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("bad-char");
    }
    if s.len() > 64 {
        return Err("too-long");
    }
    Ok(s)
}

pub fn reject_metachar_literal(s: &str) -> Result<(), &'static str> {
    if s.bytes().any(|b| matches!(b, b'\'' | b';' | b'\\' | b'\0' | b'\n')) {
        return Err("metachar");
    }
    if s.len() > 1024 {
        return Err("too-long");
    }
    Ok(())
}

pub fn allow_query_mode(mode: &str) -> Result<(), &'static str> {
    match mode {
        "parametrized" | "orm-bound" => Ok(()),
        "string-concat" => Err("forbidden-concat"),
        "" => Err("empty-mode"),
        _ => Err("unknown-mode"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ident_ok() {
        assert_eq!(safe_ident("user_id").unwrap(), "user_id");
        assert_eq!(safe_ident("1x"), Err("bad-start"));
        assert_eq!(safe_ident("a;b"), Err("bad-char"));
    }

    #[test]
    fn literal_and_mode() {
        assert_eq!(reject_metachar_literal("O'Reilly"), Err("metachar"));
        assert!(reject_metachar_literal("hello").is_ok());
        assert_eq!(allow_query_mode("string-concat"), Err("forbidden-concat"));
        assert!(allow_query_mode("parametrized").is_ok());
    }
}
