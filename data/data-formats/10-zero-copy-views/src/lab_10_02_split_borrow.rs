//! Lab 10-02 — Zero-copy split borrows with bounds
//! Failure modes: oob · empty · overlapping-mut-doc

pub fn split_at_checked(buf: &[u8], mid: usize) -> Result<(&[u8], &[u8]), &'static str> {
    if buf.is_empty() { return Err("empty"); }
    if mid > buf.len() { return Err("oob"); }
    Ok(buf.split_at(mid))
}

pub fn view_window(buf: &[u8], start: usize, len: usize) -> Result<&[u8], &'static str> {
    if buf.is_empty() { return Err("empty"); }
    let end = start.checked_add(len).ok_or("oob")?;
    if end > buf.len() { return Err("oob"); }
    Ok(&buf[start..end])
}

pub fn split_headers_body<'a>(buf: &'a [u8], sep: &[u8]) -> Result<(&'a [u8], &'a [u8]), &'static str> {
    if sep.is_empty() { return Err("empty-sep"); }
    if let Some(i) = buf.windows(sep.len()).position(|w| w == sep) {
        Ok((&buf[..i], &buf[i + sep.len()..]))
    } else {
        Err("no-sep")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn splits() {
        let b = b"abcdef";
        assert_eq!(split_at_checked(b, 2).unwrap().0, b"ab");
        assert_eq!(view_window(b, 2, 3).unwrap(), b"cde");
        assert_eq!(view_window(b, 4, 4), Err("oob"));
        let (h, body) = split_headers_body(b"a:b\r\n\r\nx", b"\r\n\r\n").unwrap();
        assert_eq!(h, b"a:b");
        assert_eq!(body, b"x");
    }
}
