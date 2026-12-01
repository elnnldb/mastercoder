//! Lab 16-02 — Z-algorithm
//!
//! **Why this matters:** The Z-array exposes longest prefix matches in one pass — alternative
//! to KMP for single-pattern and string analysis tasks.
//!
//! **Worked example:** `"aaaa"` → Z = `[0,3,2,1]` (each suffix overlap with prefix).
//!
//! **Complexity:** `O(n)` time, `O(n)` space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Z[0] = 0 by convention here; Z[i] = LCP(s[i..], s).
pub fn z_function(s: &str) -> Vec<usize> {
    let b = s.as_bytes();
    let n = b.len();
    if n == 0 {
        return Vec::new();
    }
    let mut z = vec![0usize; n];
    let (mut l, mut r) = (0usize, 0usize);
    for i in 1..n {
        if i <= r {
            z[i] = z[i - l].min(r - i + 1);
        }
        while i + z[i] < n && b[z[i]] == b[i + z[i]] {
            z[i] += 1;
        }
        if i + z[i] - 1 > r {
            l = i;
            r = i + z[i] - 1;
        }
    }
    z
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn z() {
        assert_eq!(z_function("aaaa"), vec![0, 3, 2, 1]);
        assert_eq!(z_function("abacaba"), vec![0, 0, 1, 0, 3, 0, 1]);
    }
}