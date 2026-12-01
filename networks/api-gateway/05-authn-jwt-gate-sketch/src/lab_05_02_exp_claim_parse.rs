//! Lab 05-02 — JWT structure + exp claim parse (no crypto)
//!
//! **WHY:** RFC 7519 tokens are header.payload.signature (base64url); labs validate
//! structure and `exp` field only — signature verify is out of scope.
//! **WORKED EXAMPLE:** Split JWT, decode payload JSON sketch, check exp.
//! **HARD MODE:** Wipe; rebuild structural + exp checks.

/// Minimal base64url decode for unpadded ASCII (sketch; not a full decoder).
fn b64url_decode(s: &str) -> Result<Vec<u8>, &'static str> {
    let mut t = s.replace('-', "+").replace('_', "/");
    while t.len() % 4 != 0 {
        t.push('=');
    }
    // tiny alphabet decode
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes = t.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if bytes[i] == b'=' {
            break;
        }
        let a = val(bytes[i]).ok_or("b64")?;
        let b = val(bytes[i + 1]).ok_or("b64")?;
        let c = if bytes[i + 2] == b'=' { 0 } else { val(bytes[i + 2]).ok_or("b64")? };
        let d = if bytes[i + 3] == b'=' { 0 } else { val(bytes[i + 3]).ok_or("b64")? };
        out.push((a << 2) | (b >> 4));
        if bytes[i + 2] != b'=' {
            out.push(((b & 0x0f) << 4) | (c >> 2));
        }
        if bytes[i + 3] != b'=' {
            out.push(((c & 0x03) << 6) | d);
        }
        i += 4;
    }
    Ok(out)
}

pub fn split_jwt(token: &str) -> Result<[&str; 3], &'static str> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty()) {
        return Err("expected three non-empty segments");
    }
    Ok([parts[0], parts[1], parts[2]])
}

/// Parse `"exp":<number>` from a tiny JSON object sketch (not a full JSON parser).
pub fn parse_exp_from_payload_json(json: &str) -> Result<u64, &'static str> {
    let key = "\"exp\"";
    let idx = json.find(key).ok_or("missing exp")?;
    let after = &json[idx + key.len()..];
    let after = after.trim_start().trim_start_matches(':').trim_start();
    let num: String = after
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if num.is_empty() {
        return Err("bad exp");
    }
    num.parse().map_err(|_| "bad exp")
}

pub fn exp_valid(exp: u64, now: u64) -> bool {
    exp > now
}

pub fn gate_jwt_structure_and_exp(token: &str, now: u64) -> Result<(), &'static str> {
    let [_h, payload_b64, _s] = split_jwt(token)?;
    let raw = b64url_decode(payload_b64)?;
    let json = std::str::from_utf8(&raw).map_err(|_| "utf8")?;
    let exp = parse_exp_from_payload_json(json)?;
    if !exp_valid(exp, now) {
        return Err("expired");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64url_encode(data: &[u8]) -> String {
        const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        let mut i = 0;
        while i < data.len() {
            let b0 = data[i];
            let b1 = if i + 1 < data.len() { data[i + 1] } else { 0 };
            let b2 = if i + 2 < data.len() { data[i + 2] } else { 0 };
            out.push(T[(b0 >> 2) as usize] as char);
            out.push(T[(((b0 & 3) << 4) | (b1 >> 4)) as usize] as char);
            if i + 1 < data.len() {
                out.push(T[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
            }
            if i + 2 < data.len() {
                out.push(T[(b2 & 0x3f) as usize] as char);
            }
            i += 3;
        }
        out
    }

    #[test]
    fn rejects_bad_shape() {
        assert!(split_jwt("a.b").is_err());
        assert!(split_jwt("a..c").is_err());
    }

    #[test]
    fn accepts_unexpired_structural_jwt() {
        let payload = br#"{"sub":"u1","exp":2000}"#;
        let token = format!("hdr.{}.sig", b64url_encode(payload));
        assert!(gate_jwt_structure_and_exp(&token, 1000).is_ok());
        assert!(gate_jwt_structure_and_exp(&token, 2000).is_err());
    }
}
