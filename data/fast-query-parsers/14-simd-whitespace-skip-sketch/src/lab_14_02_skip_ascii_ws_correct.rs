//! Lab 14-02 — Skip ASCII whitespace
//!
//! **WHY:** Chunk path must match scalar skip (correctness first).
//! **WORKED EXAMPLE:** skip_ws_chunked == skip_ws_scalar.
//! **HARD MODE:** Wipe; rebuild both; prove equality.

pub fn is_ascii_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
}

pub fn skip_ws_scalar(input: &[u8], mut i: usize) -> usize {
    while i < input.len() && is_ascii_ws(input[i]) {
        i += 1;
    }
    i
}

pub fn skip_ws_chunked(input: &[u8], mut i: usize) -> usize {
    while i + 8 <= input.len() {
        let mut all_ws = true;
        for j in 0..8 {
            if !is_ascii_ws(input[i + j]) {
                all_ws = false;
                break;
            }
        }
        if all_ws {
            i += 8;
        } else {
            // mixed window — finish with scalar
            return skip_ws_scalar(input, i);
        }
    }
    skip_ws_scalar(input, i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_scalar() {
        let samples: &[&[u8]] = &[
            b"",
            b"abc",
            b"   abc",
            b"\t\n\r  x",
            b"        ", // 8 spaces
            b"         y", // 9 spaces
        ];
        for s in samples {
            for start in 0..=s.len() {
                assert_eq!(
                    skip_ws_chunked(s, start),
                    skip_ws_scalar(s, start),
                    "mismatch on {s:?} start={start}"
                );
            }
        }
    }
}
