//! Lab 04-02 — Emit literal / (dist,len) tokens

use crate::lab_04_01_find_match::find_longest_match;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Lit(u8),
    Match { distance: usize, length: usize },
}

pub fn lz77_tokenize(data: &[u8], window_size: usize, min_len: usize) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let win_start = i.saturating_sub(window_size);
        let window = &data[win_start..i];
        let look = &data[i..];
        if let Some(m) = find_longest_match(window, look, min_len, 64) {
            out.push(Tok::Match {
                distance: m.distance,
                length: m.length,
            });
            i += m.length;
        } else {
            out.push(Tok::Lit(data[i]));
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_literals_and_match() {
        let data = b"hello hello";
        let toks = lz77_tokenize(data, 32, 3);
        assert!(toks.iter().any(|t| matches!(t, Tok::Match { .. })));
        assert!(toks.iter().any(|t| matches!(t, Tok::Lit(_))));
    }
}
