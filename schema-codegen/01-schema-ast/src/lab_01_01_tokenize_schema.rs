//! Lab 01-01 — Tokenize a tiny ASN.1-like teaching subset
//!
//! **WHY:** Compilers start with lexing. Teaching subset only — not X.680 full grammar.
//! **WORKED EXAMPLE:** `INTEGER` `age` `,` → Keyword/Ident/Comma tokens.
//! **HARD MODE:** Wipe; rebuild tokenizer for keywords + idents + punctuation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Keyword(String),
    Ident(String),
    Number(i64),
    LBrace,
    RBrace,
    Comma,
    ColonEq,
    Optional,
}

const KEYWORDS: &[&str] = &[
    "DEFINITIONS",
    "BEGIN",
    "END",
    "SEQUENCE",
    "INTEGER",
    "BOOLEAN",
    "OCTET",
    "STRING",
    "SIZE",
    "OPTIONAL",
];

pub fn tokenize(input: &str) -> Result<Vec<Tok>, String> {
    let mut toks = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        if c == '{' {
            chars.next();
            toks.push(Tok::LBrace);
            continue;
        }
        if c == '}' {
            chars.next();
            toks.push(Tok::RBrace);
            continue;
        }
        if c == ',' {
            chars.next();
            toks.push(Tok::Comma);
            continue;
        }
        if c == ':' {
            // ASN.1 assignment token is `::=`
            chars.next();
            if chars.peek() == Some(&':') {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    toks.push(Tok::ColonEq);
                    continue;
                }
            }
            return Err("expected '::='".into());
        }
        if c.is_ascii_digit() || (c == '-' && chars.clone().nth(1).map(|d| d.is_ascii_digit()).unwrap_or(false)) {
            let mut s = String::new();
            if c == '-' {
                s.push(chars.next().unwrap());
            }
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() {
                    s.push(chars.next().unwrap());
                } else {
                    break;
                }
            }
            toks.push(Tok::Number(s.parse().map_err(|e| format!("{e}"))?));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '-' || c == '_' {
            let mut s = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_alphanumeric() || d == '-' || d == '_' {
                    s.push(chars.next().unwrap());
                } else {
                    break;
                }
            }
            if s == "OPTIONAL" {
                toks.push(Tok::Optional);
            } else if KEYWORDS.contains(&s.as_str()) {
                toks.push(Tok::Keyword(s));
            } else {
                toks.push(Tok::Ident(s));
            }
            continue;
        }
        return Err(format!("unexpected char {c:?}"));
    }
    Ok(toks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_sequence_head() {
        let t = tokenize("Person ::= SEQUENCE { age INTEGER, name OCTET STRING OPTIONAL }").unwrap();
        assert!(t.iter().any(|x| matches!(x, Tok::Ident(s) if s == "Person")));
        assert!(t.iter().any(|x| matches!(x, Tok::Keyword(s) if s == "SEQUENCE")));
        assert!(t.iter().any(|x| matches!(x, Tok::Optional)));
        assert!(t.iter().any(|x| matches!(x, Tok::ColonEq)));
    }

    #[test]
    fn reject_junk() {
        assert!(tokenize("age @ INTEGER").is_err());
    }
}
