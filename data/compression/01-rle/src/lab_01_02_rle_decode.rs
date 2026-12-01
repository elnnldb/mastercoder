//! Lab 01-02 — RLE decode with output capacity cap

use crate::lab_01_01_rle_encode::rle_encode;

pub fn rle_decode(runs: &[(u8, u8)], max_out: usize) -> Result<Vec<u8>, &'static str> {
    let need: usize = runs.iter().map(|(n, _)| *n as usize).sum();
    if need > max_out {
        return Err("output cap exceeded");
    }
    let mut out = Vec::with_capacity(need);
    for &(n, b) in runs {
        out.extend(std::iter::repeat(b).take(n as usize));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let src = b"AAABBCCCC";
        let enc = rle_encode(src);
        let dec = rle_decode(&enc, 1024).unwrap();
        assert_eq!(dec, src);
    }

    #[test]
    fn respects_cap() {
        let enc = vec![(255, b'X'), (255, b'X')];
        assert!(rle_decode(&enc, 100).is_err());
    }
}
