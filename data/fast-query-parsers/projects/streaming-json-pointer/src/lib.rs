//! Streaming buffer + JSON Pointer extract sketch.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Default)]
pub struct JsonStream {
    buf: String,
    depth: i32,
    started: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Feed {
    NeedMore,
    Complete,
    Err(String),
}

impl JsonStream {
    pub fn push(&mut self, chunk: &str) -> Feed {
        for ch in chunk.chars() {
            self.buf.push(ch);
            match ch {
                '{' => {
                    self.started = true;
                    self.depth += 1;
                }
                '}' => {
                    self.depth -= 1;
                    if self.depth < 0 {
                        return Feed::Err("unbalanced".into());
                    }
                }
                _ => {}
            }
        }
        if self.started && self.depth == 0 {
            Feed::Complete
        } else {
            Feed::NeedMore
        }
    }

    pub fn buffer(&self) -> &str {
        &self.buf
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtErr {
    NotFound,
    BadJson,
}

pub fn extract_span(doc: &str, pointer: &str) -> Result<Span, ExtErr> {
    let tokens: Vec<String> = if pointer.is_empty() {
        vec![]
    } else if !pointer.starts_with('/') {
        return Err(ExtErr::BadJson);
    } else {
        pointer
            .split('/')
            .skip(1)
            .map(|s| s.replace("~1", "/").replace("~0", "~"))
            .collect()
    };
    if tokens.is_empty() {
        return Ok(Span {
            start: 0,
            end: doc.len(),
        });
    }
    let mut cur = Span {
        start: 0,
        end: doc.len(),
    };
    for tok in &tokens {
        let slice = &doc[cur.start..cur.end];
        let (rel_s, rel_e) = find_object_value(slice, tok)?;
        cur = Span {
            start: cur.start + rel_s,
            end: cur.start + rel_e,
        };
    }
    Ok(cur)
}

fn find_object_value(obj: &str, key: &str) -> Result<(usize, usize), ExtErr> {
    let b = obj.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    if b.get(i) != Some(&b'{') {
        return Err(ExtErr::BadJson);
    }
    i += 1;
    loop {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b.get(i) == Some(&b'}') {
            return Err(ExtErr::NotFound);
        }
        if b.get(i) != Some(&b'"') {
            return Err(ExtErr::BadJson);
        }
        i += 1;
        let ks = i;
        while i < b.len() && b[i] != b'"' {
            i += 1;
        }
        if i >= b.len() {
            return Err(ExtErr::BadJson);
        }
        let k = &obj[ks..i];
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b.get(i) != Some(&b':') {
            return Err(ExtErr::BadJson);
        }
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let (vs, ve) = value_span(obj, i)?;
        if k == key {
            return Ok((vs, ve));
        }
        i = ve;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b.get(i) == Some(&b',') {
            i += 1;
            continue;
        }
        if b.get(i) == Some(&b'}') {
            return Err(ExtErr::NotFound);
        }
        return Err(ExtErr::BadJson);
    }
}

fn value_span(s: &str, i: usize) -> Result<(usize, usize), ExtErr> {
    let b = s.as_bytes();
    match b.get(i) {
        Some(b'{') => {
            let mut depth = 0;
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
        Some(c) if c.is_ascii_digit() => {
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            Ok((i, j))
        }
        _ => Err(ExtErr::BadJson),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_then_extract() {
        let mut s = JsonStream::default();
        assert_eq!(s.push(r#"{"a":"#), Feed::NeedMore);
        assert_eq!(s.push(r#"{"b":12}}"#), Feed::Complete);
        let sp = extract_span(s.buffer(), "/a/b").unwrap();
        assert_eq!(&s.buffer()[sp.start..sp.end], "12");
    }
}
