//! Lab 04-02 — Extract without rewrite
//!
//! **WHY:** Lossless extract returns a span into the original JSON text.
//! **WORKED EXAMPLE:** Tiny object walker for {"a":{"b":1}} + "/a/b".
//! **HARD MODE:** Wipe; rebuild extract_span (no rewriting rest).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtErr {
    NotFound,
    BadJson,
}

/// Extremely small sketch: only objects with string keys and numeric/object values,
/// no spaces inside keys; optional spaces after ':' and ','.
pub fn extract_span(doc: &str, pointer: &str) -> Result<Span, ExtErr> {
    let tokens = parse_tokens(pointer)?;
    extract_final(doc, &tokens)
}

fn extract_final(doc: &str, tokens: &[String]) -> Result<Span, ExtErr> {
    let mut cur = Span { start: 0, end: doc.len() };
    for (idx, tok) in tokens.iter().enumerate() {
        let slice = &doc[cur.start..cur.end];
        let (rel_s, rel_e) = find_object_value(slice, tok)?;
        cur = Span {
            start: cur.start + rel_s,
            end: cur.start + rel_e,
        };
        if idx + 1 == tokens.len() {
            return Ok(cur);
        }
    }
    Ok(cur)
}

fn parse_tokens(pointer: &str) -> Result<Vec<String>, ExtErr> {
    if pointer.is_empty() {
        return Ok(vec![]);
    }
    if !pointer.starts_with('/') {
        return Err(ExtErr::BadJson);
    }
    Ok(pointer.split('/').skip(1).map(|s| s.replace("~1", "/").replace("~0", "~")).collect())
}

fn find_object_value(obj: &str, key: &str) -> Result<(usize, usize), ExtErr> {
    let mut i = skip_ws(obj, 0);
    if obj.as_bytes().get(i) != Some(&b'{') {
        return Err(ExtErr::BadJson);
    }
    i += 1;
    loop {
        i = skip_ws(obj, i);
        if obj.as_bytes().get(i) == Some(&b'}') {
            return Err(ExtErr::NotFound);
        }
        let (k, ni) = read_key(obj, i)?;
        i = skip_ws(obj, ni);
        if obj.as_bytes().get(i) != Some(&b':') {
            return Err(ExtErr::BadJson);
        }
        i = skip_ws(obj, i + 1);
        let (vs, ve) = value_span(obj, i)?;
        if k == key {
            return Ok((vs, ve));
        }
        i = ve;
        i = skip_ws(obj, i);
        if obj.as_bytes().get(i) == Some(&b',') {
            i += 1;
            continue;
        }
        if obj.as_bytes().get(i) == Some(&b'}') {
            return Err(ExtErr::NotFound);
        }
        return Err(ExtErr::BadJson);
    }
}

fn skip_ws(s: &str, mut i: usize) -> usize {
    let b = s.as_bytes();
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn read_key(s: &str, i: usize) -> Result<(String, usize), ExtErr> {
    let b = s.as_bytes();
    if b.get(i) != Some(&b'"') {
        return Err(ExtErr::BadJson);
    }
    let mut j = i + 1;
    let mut out = String::new();
    while j < b.len() {
        match b[j] {
            b'"' => return Ok((out, j + 1)),
            c => {
                out.push(c as char);
                j += 1;
            }
        }
    }
    Err(ExtErr::BadJson)
}

fn value_span(s: &str, i: usize) -> Result<(usize, usize), ExtErr> {
    let b = s.as_bytes();
    match b.get(i) {
        Some(b'{') => {
            let mut depth = 0usize;
            let mut j = i;
            while j < b.len() {
                match b[j] {
                    b'{' => depth += 1,
                    b'}' => {
                        depth -= 1;
                        if depth == 0 {
                            return Ok((i, j + 1));
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            Err(ExtErr::BadJson)
        }
        Some(c) if c.is_ascii_digit() || *c == b'-' => {
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            Ok((i, j))
        }
        Some(b'"') => {
            let mut j = i + 1;
            while j < b.len() {
                if b[j] == b'"' {
                    return Ok((i, j + 1));
                }
                j += 1;
            }
            Err(ExtErr::BadJson)
        }
        _ => Err(ExtErr::BadJson),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_span_into_original() {
        let doc = r#"{"a":{"b":12}}"#;
        let sp = extract_span(doc, "/a/b").unwrap();
        assert_eq!(&doc[sp.start..sp.end], "12");
        assert_eq!(doc[sp.start..].as_ptr(), doc.as_ptr().wrapping_add(sp.start));
    }

    #[test]
    fn not_found() {
        let doc = r#"{"a":1}"#;
        assert_eq!(extract_span(doc, "/z"), Err(ExtErr::NotFound));
    }
}
