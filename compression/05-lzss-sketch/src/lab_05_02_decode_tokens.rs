//! Lab 05-02 — Decode LZSS flag stream into bytes with window

use crate::lab_05_01_encode_flags::{encode, LzssTok};

pub fn decode(stream: &[u8], max_out: usize) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < stream.len() {
        let flag = stream[i];
        i += 1;
        match flag {
            0 => {
                if i >= stream.len() {
                    return Err("truncated literal");
                }
                if out.len() + 1 > max_out {
                    return Err("cap");
                }
                out.push(stream[i]);
                i += 1;
            }
            1 => {
                if i + 3 > stream.len() {
                    return Err("truncated ref");
                }
                let dist = u16::from_be_bytes([stream[i], stream[i + 1]]) as usize;
                let len = stream[i + 2] as usize;
                i += 3;
                if dist == 0 || dist > out.len() {
                    return Err("bad dist");
                }
                if out.len() + len > max_out {
                    return Err("cap");
                }
                for _ in 0..len {
                    let b = out[out.len() - dist];
                    out.push(b);
                }
            }
            _ => return Err("bad flag"),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_ref() {
        // manually: literal A B C then ref dist=3 len=3 → ABCABC
        let toks = vec![
            LzssTok::Lit(b'A'),
            LzssTok::Lit(b'B'),
            LzssTok::Lit(b'C'),
            LzssTok::Ref { dist: 3, len: 3 },
        ];
        let enc = encode(&toks);
        let dec = decode(&enc, 64).unwrap();
        assert_eq!(dec, b"ABCABC");
    }
}
