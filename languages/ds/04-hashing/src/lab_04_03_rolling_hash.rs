//! Lab 04-03 — Rabin–Karp style rolling hash search
//!
//! **Why this matters:** Rolling hashes compare substrings in O(1) amortized after preprocessing,
//! enabling multi-pattern and streaming search; always verify hash matches to dodge collisions.
//!
//! **Worked example:** `"aaaaa"`, pattern `"aa"` → windows at 0,1,2,3 all hash-equal → `[0,1,2,3]`.
//!
//! **Complexity:** `O(n + m)` expected with base-rolling; `O(n)` space for results.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

/// Return starting indices where `pattern` occurs in `text` (byte-oriented ASCII).
/// Empty pattern → empty vec. Use a rolling hash; verify matches to avoid collisions.
pub fn find_anagram_indices(text: &str, pattern: &str) -> Vec<usize> {
    if pattern.is_empty() {
        return Vec::new();
    }
    let tb = text.as_bytes();
    let pb = pattern.as_bytes();
    let n = tb.len();
    let m = pb.len();
    if m > n {
        return Vec::new();
    }
    const BASE: u64 = 257;
    const MOD: u64 = 1_000_000_007;

    let mut ph = 0u64;
    for &b in pb {
        ph = (ph * BASE + b as u64) % MOD;
    }
    let mut pow = 1u64;
    pow = 1;
    for _ in 1..m {
        pow = (pow * BASE) % MOD;
    }

    let mut th = 0u64;
    for i in 0..m {
        th = (th * BASE + tb[i] as u64) % MOD;
    }
    let mut out = Vec::new();
    if th == ph && &tb[0..m] == pb {
        out.push(0);
    }
    for start in 1..=n - m {
        // Roll: subtract leading char, add new trailing char.
        th = (th + MOD - (tb[start - 1] as u64 * pow) % MOD) % MOD;
        th = (th * BASE + tb[start + m - 1] as u64) % MOD;
        if th == ph && &tb[start..start + m] == pb {
            out.push(start);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search() {
        assert_eq!(find_anagram_indices("aaaaa", "aa"), vec![0, 1, 2, 3]);
        assert_eq!(find_anagram_indices("hello", "ll"), vec![2]);
        assert_eq!(find_anagram_indices("hello", "world"), Vec::<usize>::new());
        assert_eq!(find_anagram_indices("abc", ""), Vec::<usize>::new());
    }
}