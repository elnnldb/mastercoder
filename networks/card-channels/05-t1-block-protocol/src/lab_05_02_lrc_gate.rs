//! Lab 05-02 — T=1 LRC validation gate
//! Failure modes: lrc-fail · truncated-block · bad-len

use crate::lab_05_01_t1_blocks::{T1Block, parse_block};

pub fn lrc_of(bytes_without_epilogue: &[u8]) -> u8 {
    bytes_without_epilogue.iter().fold(0u8, |a, b| a ^ b)
}

pub fn verify_lrc(block_bytes: &[u8]) -> Result<T1Block, &'static str> {
    let block = parse_block(block_bytes)?;
    let body = &block_bytes[..block_bytes.len() - 1];
    let expect = lrc_of(body);
    if expect != block.lrc {
        return Err("lrc-fail");
    }
    // Including LRC, XOR of whole block should be 0
    let all = block_bytes.iter().fold(0u8, |a, b| a ^ b);
    if all != 0 {
        return Err("lrc-fail");
    }
    Ok(block)
}

pub fn corrupt_and_detect(good: &[u8]) -> Result<(), &'static str> {
    if good.is_empty() {
        return Err("truncated-block");
    }
    let mut bad = good.to_vec();
    let last = bad.len() - 1;
    bad[last] ^= 0xFF;
    match verify_lrc(&bad) {
        Err("lrc-fail") => Ok(()),
        Ok(_) => Err("missed-lrc-fail"),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_05_01_t1_blocks::encode_i_block;

    #[test]
    fn lrc_ok() {
        let raw = encode_i_block(0x21, 0x00, &[0xAA, 0xBB, 0xCC]).unwrap();
        let b = verify_lrc(&raw).unwrap();
        assert_eq!(b.len, 3);
    }

    #[test]
    fn lrc_fail() {
        let mut raw = encode_i_block(0x00, 0x00, &[0x01]).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0x01;
        assert_eq!(verify_lrc(&raw), Err("lrc-fail"));
        let good = encode_i_block(0x00, 0x00, &[0x10, 0x20]).unwrap();
        assert!(corrupt_and_detect(&good).is_ok());
    }
}
