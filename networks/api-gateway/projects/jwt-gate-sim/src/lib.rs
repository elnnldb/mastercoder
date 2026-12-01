//! Structural JWT gate — no JWS crypto.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateErr { Missing, Malformed, Expired, BadBearer }

pub fn extract_bearer(auth: &str) -> Result<&str, GateErr> {
    let t = auth.trim();
    if t.is_empty() { return Err(GateErr::Missing); }
    let rest = t.strip_prefix("Bearer ").or_else(|| t.strip_prefix("bearer ")).ok_or(GateErr::BadBearer)?;
    if rest.is_empty() { return Err(GateErr::Missing); }
    Ok(rest)
}

pub fn split_jwt(token: &str) -> Result<[&str; 3], GateErr> {
    let parts: Vec<_> = token.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty()) {
        return Err(GateErr::Malformed);
    }
    Ok([parts[0], parts[1], parts[2]])
}

/// payload is toy base64url JSON containing "exp":N — minimal parse
pub fn exp_from_payload(payload_b64: &str) -> Result<u64, GateErr> {
    // accept raw JSON for lab simplicity if starts with {
    let s = if payload_b64.starts_with('{') {
        payload_b64.to_string()
    } else {
        // decode std base64 with url-safe replace
        let padded = match payload_b64.len() % 4 {
            2 => format!("{}==", payload_b64),
            3 => format!("{}=", payload_b64),
            _ => payload_b64.to_string(),
        };
        let remapped = padded.replace('-', "+").replace('_', "/");
        let bytes = b64_decode(&remapped).map_err(|_| GateErr::Malformed)?;
        String::from_utf8(bytes).map_err(|_| GateErr::Malformed)?
    };
    let key = "\"exp\":";
    let i = s.find(key).ok_or(GateErr::Malformed)?;
    let rest = &s[i + key.len()..];
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if num.is_empty() { return Err(GateErr::Malformed); }
    num.parse().map_err(|_| GateErr::Malformed)
}

fn b64_decode(s: &str) -> Result<Vec<u8>, ()> {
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
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 < bytes.len() || (i < bytes.len() && bytes[i] != b'=') {
        if i + 3 >= bytes.len() { break; }
        let (a,b,c,d) = (bytes[i], bytes[i+1], bytes[i+2], bytes[i+3]);
        i += 4;
        let av = val(a).ok_or(())?;
        let bv = val(b).ok_or(())?;
        out.push((av << 2) | (bv >> 4));
        if c != b'=' {
            let cv = val(c).ok_or(())?;
            out.push(((bv & 0xf) << 4) | (cv >> 2));
            if d != b'=' {
                let dv = val(d).ok_or(())?;
                out.push(((cv & 0x3) << 6) | dv);
            }
        }
    }
    Ok(out)
}

pub fn allow(auth_header: &str, now: u64) -> Result<(), GateErr> {
    let tok = extract_bearer(auth_header)?;
    let parts = split_jwt(tok)?;
    let exp = exp_from_payload(parts[1])?;
    if exp <= now { return Err(GateErr::Expired); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_and_expired() {
        let payload = r#"{"exp":200}"#;
        let token = format!("hdr.{payload}.sig");
        let auth = format!("Bearer {token}");
        assert!(allow(&auth, 100).is_ok());
        assert_eq!(allow(&auth, 200), Err(GateErr::Expired));
    }

    #[test]
    fn malformed_closed() {
        assert_eq!(allow("Bearer a.b", 1), Err(GateErr::Malformed));
        assert_eq!(allow("Basic x", 1), Err(GateErr::BadBearer));
        assert_eq!(allow("", 1), Err(GateErr::Missing));
    }
}
