//! Lab 16-01 — KMP prefix function + search
//!
//! **Why this matters:** KMP avoids re-scanning text by reusing the longest border prefix —
//! linear-time pattern matching with a reusable failure function.
//!
//! **Worked example:** `"aabaaab"` prefix function `[0,1,0,1,2,2,3]` feeds shift on mismatch.
//!
//! **Complexity:** Build π and search `O(n + m)`; space `O(m)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// π[i] = longest proper prefix that is also suffix of s[0..=i].
pub fn prefix_function(s: &str) -> Vec<usize> {
    let b = s.as_bytes();
    let mut pi = vec![0usize; b.len()];
    for i in 1..b.len() {
        let mut j = pi[i - 1];
        while j > 0 && b[i] != b[j] {
            j = pi[j - 1];
        }
        if b[i] == b[j] {
            j += 1;
        }
        pi[i] = j;
    }
    pi
}

/// All start indices of pattern in text.
pub fn kmp_search(text: &str, pattern: &str) -> Vec<usize> {
    if pattern.is_empty() {
        return Vec::new();
    }
    let pi = prefix_function(pattern);
    let t = text.as_bytes();
    let p = pattern.as_bytes();
    let mut j = 0usize;
    let mut out = Vec::new();
    for (i, &tb) in t.iter().enumerate() {
        while j > 0 && tb != p[j] {
            j = pi[j - 1];
        }
        if tb == p[j] {
            j += 1;
        }
        if j == p.len() {
            out.push(i + 1 - p.len());
            j = pi[j - 1];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kmp() {
        assert_eq!(prefix_function("aabaaab"), vec![0, 1, 0, 1, 2, 2, 3]);
        assert_eq!(kmp_search("ababcababa", "aba"), vec![0, 5, 7]);
        assert_eq!(kmp_search("aaaa", "aa"), vec![0, 1, 2]);
    }
}