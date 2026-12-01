//! Lab 04-01 — Find longest match in a sliding window

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    pub distance: usize,
    pub length: usize,
}

pub fn find_longest_match(
    window: &[u8],
    look: &[u8],
    min_len: usize,
    max_len: usize,
) -> Option<Match> {
    if look.len() < min_len || window.is_empty() {
        return None;
    }
    let max_len = max_len.min(look.len());
    let mut best: Option<Match> = None;
    for dist in 1..=window.len() {
        let start = window.len() - dist;
        let mut len = 0;
        while len < max_len && start + len < window.len() && window[start + len] == look[len] {
            len += 1;
        }
        if len >= min_len && best.map(|b| len > b.length).unwrap_or(true) {
            best = Some(Match {
                distance: dist,
                length: len,
            });
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_match() {
        let window = b"abcxyzabc";
        let look = b"abcQQ";
        let m = find_longest_match(window, look, 3, 258).unwrap();
        assert_eq!(m.length, 3);
        assert_eq!(m.distance, 3);
    }
}
