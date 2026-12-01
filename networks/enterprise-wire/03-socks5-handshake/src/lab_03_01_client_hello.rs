//! Lab 03-01 — SOCKS5 client greeting (RFC 1928)
//!
//! **WHY:** Version and method list must be fully present before policy.
//! **HARD MODE:** Wipe; rebuild `parse_socks5_greeting`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Socks5Greeting<'a> {
    pub methods: &'a [u8],
}

pub const SOCKS_VERSION: u8 = 5;

pub fn parse_socks5_greeting(buf: &[u8]) -> Result<Socks5Greeting<'_>, &'static str> {
    if buf.len() < 2 {
        return Err("short");
    }
    if buf[0] != SOCKS_VERSION {
        return Err("bad-version");
    }
    let nmethods = buf[1] as usize;
    if nmethods > 8 {
        return Err("too-many-methods");
    }
    let need = 2 + nmethods;
    if buf.len() < need {
        return Err("truncated-methods");
    }
    Ok(Socks5Greeting {
        methods: &buf[2..need],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let buf = [5, 2, 0, 2];
        let g = parse_socks5_greeting(&buf).unwrap();
        assert_eq!(g.methods, &[0, 2]);
    }

    #[test]
    fn rejects_v4() {
        assert_eq!(parse_socks5_greeting(&[4, 1, 0]), Err("bad-version"));
    }
}
