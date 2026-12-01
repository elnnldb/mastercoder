//! Lab 09-01 — Optional field forward compat
//!
//! **WHY:** Readers must ignore unknown fields for evolution.
//! **WORKED EXAMPLE:** v1 reader skips field 99 from v2 message.
//! **HARD MODE:** Rebuild field map with skip.

#[derive(Debug, PartialEq, Eq)]
pub enum PbError { Truncated, BadWireType }

fn decode_varint(buf: &[u8]) -> Result<(u64, usize), PbError> {
    let mut result = 0u64; let mut shift = 0u32;
    for (i, b) in buf.iter().enumerate() {
        result |= ((*b as u64) & 0x7f) << shift;
        if *b & 0x80 == 0 { return Ok((result, i + 1)); }
        shift += 7;
        if shift >= 64 { return Err(PbError::BadWireType); }
    }
    Err(PbError::Truncated)
}

fn skip_value(buf: &[u8], wt: u64) -> Result<usize, PbError> {
    match wt {
        0 => decode_varint(buf).map(|(_, n)| n),
        1 => if buf.len() < 8 { Err(PbError::Truncated) } else { Ok(8) },
        5 => if buf.len() < 4 { Err(PbError::Truncated) } else { Ok(4) },
        2 => {
            let (len, n) = decode_varint(buf)?;
            let total = n + len as usize;
            if buf.len() < total { Err(PbError::Truncated) } else { Ok(total) }
        }
        _ => Err(PbError::BadWireType),
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct MsgV1 { pub id: u64 }

pub fn decode_msg_v1(mut buf: &[u8]) -> Result<MsgV1, PbError> {
    let mut msg = MsgV1::default();
    while !buf.is_empty() {
        let (key, n) = decode_varint(buf)?;
        buf = &buf[n..];
        let field = (key >> 3) as u32;
        let wt = key & 7;
        match (field, wt) {
            (1, 0) => {
                let (v, m) = decode_varint(buf)?;
                msg.id = v;
                buf = &buf[m..];
            }
            (_, wt) => {
                let m = skip_value(buf, wt)?;
                buf = &buf[m..];
            }
        }
    }
    Ok(msg)
}

fn encode_varint(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut b = (v & 0x7f) as u8; v >>= 7;
        if v != 0 { b |= 0x80; out.push(b); } else { out.push(b); break; }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_unknown() {
        let mut buf = encode_varint((1 << 3) | 0);
        buf.extend(encode_varint(7));
        buf.extend(encode_varint((99 << 3) | 0));
        buf.extend(encode_varint(1));
        assert_eq!(decode_msg_v1(&buf).unwrap(), MsgV1 { id: 7 });
    }
}
