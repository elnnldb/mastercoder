//! Lab 03-02 — SOCKS5 server method selection allowlist
//!
//! **WHY:** Accepting weak auth methods defeats enterprise egress policy.
//! **WORKED EXAMPLE:** Pick first client method intersecting server allowlist.
//! **HARD MODE:** Wipe; rebuild `select_method`.

pub const METHOD_NO_AUTH: u8 = 0;
pub const METHOD_USERPASS: u8 = 2;
pub const METHOD_NONE: u8 = 0xFF;

pub fn select_method(client: &[u8], server_allow: &[u8]) -> Option<u8> {
    for m in client {
        if server_allow.contains(m) {
            return Some(*m);
        }
    }
    None
}

pub fn reply_method(chosen: Option<u8>) -> Vec<u8> {
    match chosen {
        Some(m) => vec![5, m],
        None => vec![5, METHOD_NONE],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_allowed() {
        assert_eq!(
            select_method(&[3, 2, 0], &[2]),
            Some(METHOD_USERPASS)
        );
    }

    #[test]
    fn none_reject() {
        assert_eq!(select_method(&[0], &[2]), None);
        assert_eq!(reply_method(None), vec![5, 0xFF]);
    }
}
