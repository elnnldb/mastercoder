//! Lab 02-01 — bind_transmitter C-octet fields
//!
//! **WHY:** ESME bind carries system_id, password, system_type as C-Octet Strings.
//! **WORKED EXAMPLE:** Parse NUL-terminated fields from a body sketch.
//! **HARD MODE:** Wipe; rebuild C-octet walker.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindTransmitter {
    pub system_id: String,
    pub password: String,
    pub system_type: String,
    pub interface_version: u8,
}

fn read_cstring(buf: &[u8], i: &mut usize) -> Option<String> {
    let start = *i;
    while *i < buf.len() && buf[*i] != 0 {
        *i += 1;
    }
    if *i >= buf.len() {
        return None;
    }
    let s = std::str::from_utf8(&buf[start..*i]).ok()?.to_string();
    *i += 1;
    Some(s)
}

pub fn parse_bind_transmitter_body(buf: &[u8]) -> Option<BindTransmitter> {
    let mut i = 0;
    let system_id = read_cstring(buf, &mut i)?;
    let password = read_cstring(buf, &mut i)?;
    let system_type = read_cstring(buf, &mut i)?;
    if i >= buf.len() {
        return None;
    }
    let interface_version = buf[i];
    Some(BindTransmitter {
        system_id,
        password,
        system_type,
        interface_version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fields() {
        let mut body = Vec::new();
        body.extend_from_slice(b"esme01\0");
        body.extend_from_slice(b"secret\0");
        body.extend_from_slice(b"SMPP\0");
        body.push(0x34);
        let b = parse_bind_transmitter_body(&body).unwrap();
        assert_eq!(b.system_id, "esme01");
        assert_eq!(b.password, "secret");
        assert_eq!(b.system_type, "SMPP");
        assert_eq!(b.interface_version, 0x34);
    }

    #[test]
    fn rejects_missing_nul() {
        assert!(parse_bind_transmitter_body(b"esme01").is_none());
    }
}
