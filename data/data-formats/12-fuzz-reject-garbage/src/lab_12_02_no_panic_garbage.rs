//! Lab 12-02 — No panic on garbage
//!
//! **WHY:** Fuzz goal: never panic; always Result/None.
//! **WORKED EXAMPLE:** random bytes → Err, not panic.
//! **HARD MODE:** Rebuild total parser over garbage corpus.

use crate::lab_12_01_reject_invalid::decode_checked;

pub fn try_parse_any(buf: &[u8]) -> bool {
    decode_checked(buf, 64).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garbage_no_panic() {
        let corpus: &[&[u8]] = &[
            &[], &[0xff; 3], &[0xff; 16], b"not a frame", &[0,0,0,255], &[0,0,0,1, 0],
        ];
        for g in corpus {
            let _ = try_parse_any(g);
        }
    }
}
