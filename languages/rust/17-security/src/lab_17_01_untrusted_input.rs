//! Lab 17-01 — Untrusted input
//!
//! # Learn the hard way
//!
//! Length prefixes lie. Cap sizes. Reject truncated frames. This is how
//! you stop trivial DoS / panic from hostile bytes.

pub fn parse_frame(input: &[u8], max: usize) -> Result<&[u8], &'static str> {
    if input.is_empty() {
        return Err("empty");
    }
    let len = input[0] as usize;
    if len > max {
        return Err("too large");
    }
    let rest = &input[1..];
    if rest.len() != len {
        return Err("length mismatch");
    }
    Ok(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame() {
        assert_eq!(parse_frame(&[3, b'a', b'b', b'c'], 8).unwrap(), b"abc");
        assert!(parse_frame(&[5, 1, 2], 8).is_err());
        assert!(parse_frame(&[9, 0, 0, 0, 0, 0, 0, 0, 0, 0], 8).is_err());
    }
}
