//! Lab 06-01 — Fixed-size chunker
//!
//! **WHY:** RAG indexes need bounded chunks for retrieval.
//! **WORKED EXAMPLE:** Split by character window (no overlap).
//! **HARD MODE:** Wipe; rebuild chunk_fixed.

pub fn chunk_fixed(text: &str, size: usize) -> Vec<String> {
    if size == 0 {
        return vec![];
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return vec![];
    }
    chars
        .chunks(size)
        .map(|c| c.iter().collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_zero() {
        assert!(chunk_fixed("", 4).is_empty());
        assert!(chunk_fixed("abcd", 0).is_empty());
    }

    #[test]
    fn splits_evenly() {
        assert_eq!(
            chunk_fixed("abcdefgh", 4),
            vec!["abcd".to_string(), "efgh".to_string()]
        );
    }

    #[test]
    fn remainder_last() {
        assert_eq!(
            chunk_fixed("abcde", 2),
            vec!["ab".to_string(), "cd".to_string(), "e".to_string()]
        );
    }
}
