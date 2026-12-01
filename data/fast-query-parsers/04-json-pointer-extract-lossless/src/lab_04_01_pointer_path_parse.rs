//! Lab 04-01 — Pointer path parse
//!
//! **WHY:** RFC 6901 tokens (~1 => /, ~0 => ~) must decode exactly.
//! **WORKED EXAMPLE:** Parse "/a~1b/0" into ["a/b","0"].
//! **HARD MODE:** Wipe; rebuild parse_pointer.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PtrErr {
    MustStartWithSlash,
    Empty,
}

pub fn parse_pointer(ptr: &str) -> Result<Vec<String>, PtrErr> {
    if ptr.is_empty() {
        return Ok(vec![]);
    }
    if !ptr.starts_with('/') {
        return Err(PtrErr::MustStartWithSlash);
    }
    let mut out = Vec::new();
    for raw in ptr.split('/').skip(1) {
        let mut s = String::new();
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '~' {
                match chars.next() {
                    Some('0') => s.push('~'),
                    Some('1') => s.push('/'),
                    _ => s.push('~'),
                }
            } else {
                s.push(c);
            }
        }
        out.push(s);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_escapes() {
        assert_eq!(
            parse_pointer("/a~1b/0").unwrap(),
            vec!["a/b".to_string(), "0".to_string()]
        );
        assert_eq!(parse_pointer("/m~0n").unwrap(), vec!["m~n".to_string()]);
    }

    #[test]
    fn root_empty() {
        assert_eq!(parse_pointer("").unwrap(), Vec::<String>::new());
    }

    #[test]
    fn must_slash() {
        assert_eq!(parse_pointer("a/b"), Err(PtrErr::MustStartWithSlash));
    }
}
