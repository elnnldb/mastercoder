//! Lab 01-01 — RLE encode: (count,u8) pairs, count in 1..=255

pub fn rle_encode(input: &[u8]) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    if input.is_empty() {
        return out;
    }
    let mut cur = input[0];
    let mut n: u8 = 1;
    for &b in &input[1..] {
        if b == cur && n < 255 {
            n += 1;
        } else {
            out.push((n, cur));
            cur = b;
            n = 1;
        }
    }
    out.push((n, cur));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_runs() {
        assert_eq!(rle_encode(b"AAABB"), vec![(3, b'A'), (2, b'B')]);
        assert!(rle_encode(b"").is_empty());
        let long = vec![b'Z'; 300];
        let enc = rle_encode(&long);
        assert_eq!(enc, vec![(255, b'Z'), (45, b'Z')]);
    }
}
