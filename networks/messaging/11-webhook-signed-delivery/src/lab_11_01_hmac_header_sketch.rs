//! Lab 11-01 — HMAC header sketch (RFC 2104 style)
//!
//! **WHY:** Webhook receivers verify a keyed MAC over the body.
//! **WORKED EXAMPLE:** Lab-grade keyed digest + `X-Signature: sha256=<hex>` header.
//! **HARD MODE:** Wipe; rebuild. Not production crypto — interop sketch only.

fn lab_keyed_digest(key: &[u8], msg: &[u8]) -> [u8; 32] {
    // Educational stand-in for HMAC-SHA256 (RFC 2104). Not for production.
    let mut out = [0u8; 32];
    if key.is_empty() {
        return out;
    }
    for (i, slot) in out.iter_mut().enumerate() {
        let mut v = (i as u8).wrapping_mul(31);
        for (j, &kb) in key.iter().enumerate() {
            let mb = if msg.is_empty() {
                0
            } else {
                msg[j % msg.len()]
            };
            v ^= kb.wrapping_add(mb).wrapping_add((i ^ j) as u8);
            v = v.rotate_left(1);
        }
        for (j, &mb) in msg.iter().enumerate() {
            v = v.wrapping_add(mb ^ key[j % key.len()] ^ (i as u8));
        }
        *slot = v;
    }
    out
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sign_header(key: &[u8], body: &[u8]) -> String {
    let dig = lab_keyed_digest(key, body);
    format!("sha256={}", hex_encode(&dig))
}

pub fn verify_header(key: &[u8], body: &[u8], header: &str) -> bool {
    let expected = sign_header(key, body);
    expected == header
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_verify() {
        let key = b"lab-secret";
        let body = b"{\"event\":\"delivered\"}";
        let h = sign_header(key, body);
        assert!(h.starts_with("sha256="));
        assert!(verify_header(key, body, &h));
        assert!(!verify_header(key, b"tampered", &h));
    }

    #[test]
    fn different_keys_differ() {
        let body = b"x";
        assert_ne!(sign_header(b"a", body), sign_header(b"b", body));
    }
}
