//! Lab 02-02 — bind_transmitter_resp system_id
//!
//! **WHY:** Bind response echoes SMSC system_id as C-Octet String.
//! **WORKED EXAMPLE:** Encode/decode bind_resp body.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindResp {
    pub system_id: String,
}

pub fn encode_bind_resp(resp: &BindResp) -> Vec<u8> {
    let mut out = resp.system_id.as_bytes().to_vec();
    out.push(0);
    out
}

pub fn parse_bind_resp(buf: &[u8]) -> Option<BindResp> {
    if buf.is_empty() {
        return None;
    }
    let end = buf.iter().position(|&b| b == 0)?;
    let system_id = std::str::from_utf8(&buf[..end]).ok()?.to_string();
    Some(BindResp { system_id })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let r = BindResp {
            system_id: "SMSC01".into(),
        };
        let bytes = encode_bind_resp(&r);
        assert_eq!(parse_bind_resp(&bytes), Some(r));
    }

    #[test]
    fn rejects_empty() {
        assert!(parse_bind_resp(&[]).is_none());
        assert!(parse_bind_resp(b"no-nul").is_none());
    }
}
