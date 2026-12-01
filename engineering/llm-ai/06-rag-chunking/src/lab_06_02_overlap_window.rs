//! Lab 06-02 — Overlap window chunker
//!
//! **WHY:** Overlap preserves boundary context across chunks.
//! **WORKED EXAMPLE:** Sliding window with stride = size - overlap.
//! **HARD MODE:** Wipe; rebuild chunk_overlap.

pub fn chunk_overlap(text: &str, size: usize, overlap: usize) -> Vec<String> {
    if size == 0 || overlap >= size {
        return vec![];
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return vec![];
    }
    let stride = size - overlap;
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < chars.len() {
        let end = (start + size).min(chars.len());
        out.push(chars[start..end].iter().collect());
        if end == chars.len() {
            break;
        }
        start += stride;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_params() {
        assert!(chunk_overlap("abcd", 0, 0).is_empty());
        assert!(chunk_overlap("abcd", 2, 2).is_empty());
    }

    #[test]
    fn overlap_preserves_boundary() {
        // size=4, overlap=2 → stride 2: abcd, cdef, efgh
        let chunks = chunk_overlap("abcdefgh", 4, 2);
        assert_eq!(chunks[0], "abcd");
        assert_eq!(chunks[1], "cdef");
        assert!(chunks[0].ends_with("cd"));
        assert!(chunks[1].starts_with("cd"));
    }

    #[test]
    fn short_text_one_chunk() {
        assert_eq!(chunk_overlap("hi", 10, 2), vec!["hi".to_string()]);
    }
}
