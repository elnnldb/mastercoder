//! Lab 13-01 — Table-driven RLE ratio goldens

pub fn rle_len(input: &[u8]) -> usize {
    if input.is_empty() {
        return 0;
    }
    let mut runs = 1usize;
    let mut cur = input[0];
    let mut n = 1u8;
    for &b in &input[1..] {
        if b == cur && n < 255 {
            n += 1;
        } else {
            runs += 1;
            cur = b;
            n = 1;
        }
    }
    runs * 2 // teaching: each run stored as count+byte
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goldens() {
        let table = [
            (b"".as_slice(), 0usize),
            (b"A".as_slice(), 2),
            (b"AAA".as_slice(), 2),
            (b"AB".as_slice(), 4),
        ];
        for (input, expect) in table {
            assert_eq!(rle_len(input), expect, "input={input:?}");
        }
    }
}
