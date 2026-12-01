//! Lab 04-02 — Group anagrams
//!
//! **Why this matters:** Anagram grouping is canonical hash-key design: map a canonical signature
//! (sorted letters or count vector) to a bucket of equivalent strings.
//!
//! **Worked example:** `"eat"`, `"tea"`, `"ate"` share sorted key `"aet"` → one group.
//!
//! **Complexity:** Grouping `O(n · k log k)` with sort keys; `O(n · k)` with 26-count keys.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::collections::HashMap;

/// Group strings that are anagrams; order of groups and within groups may vary —
/// tests will normalize.
pub fn group_anagrams(strs: &[String]) -> Vec<Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for s in strs {
        let mut key: Vec<char> = s.chars().collect();
        key.sort_unstable();
        let key: String = key.into_iter().collect();
        map.entry(key).or_default().push(s.clone());
    }
    map.into_values().collect()
}

pub fn is_anagram(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut ca: Vec<char> = a.chars().collect();
    let mut cb: Vec<char> = b.chars().collect();
    ca.sort_unstable();
    cb.sort_unstable();
    ca == cb
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(mut groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
        for g in &mut groups {
            g.sort();
        }
        groups.sort_by(|a, b| a[0].cmp(&b[0]));
        groups
    }

    #[test]
    fn anagrams() {
        assert!(is_anagram("listen", "silent"));
        assert!(!is_anagram("foo", "bar"));
        let input = ["eat", "tea", "tan", "ate", "nat", "bat"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        let got = normalize(group_anagrams(&input));
        assert_eq!(got.len(), 3);
        let eat = vec!["ate".to_string(), "eat".to_string(), "tea".to_string()];
        assert!(got.iter().any(|g| g == &eat));
    }
}