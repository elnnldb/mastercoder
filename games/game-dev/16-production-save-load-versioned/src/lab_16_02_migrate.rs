//! Lab 16-02 — Save migrate
//!
//! **WHY:** Old saves must migrate forward on load.
//! **WORKED EXAMPLE:** v1 (hp u8) → v2 (hp u16) payload.
//! **HARD MODE:** Wipe; rebuild migrator.

use crate::lab_16_01_versioned_header::{decode_header, encode_header, SaveHeader};

pub const CURRENT: u16 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveV2 {
    pub hp: u16,
    pub level: u8,
}

pub fn encode_v2(s: &SaveV2) -> Vec<u8> {
    let payload = {
        let mut p = Vec::with_capacity(3);
        p.extend_from_slice(&s.hp.to_le_bytes());
        p.push(s.level);
        p
    };
    let mut out = encode_header(SaveHeader {
        version: CURRENT,
        payload_len: payload.len() as u32,
    })
    .to_vec();
    out.extend_from_slice(&payload);
    out
}

pub fn migrate_and_load(bytes: &[u8]) -> Result<SaveV2, &'static str> {
    let h = decode_header(bytes)?;
    let payload = bytes.get(10..10 + h.payload_len as usize).ok_or("truncated")?;
    match h.version {
        1 => {
            // v1: hp:u8, level:u8
            if payload.len() < 2 {
                return Err("short v1");
            }
            Ok(SaveV2 {
                hp: payload[0] as u16,
                level: payload[1],
            })
        }
        2 => {
            if payload.len() < 3 {
                return Err("short v2");
            }
            Ok(SaveV2 {
                hp: u16::from_le_bytes([payload[0], payload[1]]),
                level: payload[2],
            })
        }
        _ => Err("unsupported version"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_16_01_versioned_header::encode_header;

    #[test]
    fn loads_v2_and_migrates_v1() {
        let v2 = encode_v2(&SaveV2 { hp: 300, level: 5 });
        assert_eq!(migrate_and_load(&v2).unwrap(), SaveV2 { hp: 300, level: 5 });

        let mut v1 = encode_header(SaveHeader {
            version: 1,
            payload_len: 2,
        })
        .to_vec();
        v1.extend_from_slice(&[100u8, 3u8]);
        assert_eq!(migrate_and_load(&v1).unwrap(), SaveV2 { hp: 100, level: 3 });
    }
}
