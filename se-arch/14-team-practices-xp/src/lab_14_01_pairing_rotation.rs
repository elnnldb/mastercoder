//! Lab 14-01 — Pairing rotation
//!
//! **WHY:** XP pairing needs fair rotation so knowledge spreads.
//! **WORKED EXAMPLE:** round-robin pairs from a team list.
//! **HARD MODE:** blank and rebuild.

use std::collections::{HashMap, HashSet};

pub fn pairs_for_round(people: &[&str], round_idx: usize) -> Vec<(String, String)> {
    if people.len() < 2 {
        return vec![];
    }
    let n = people.len();
    let rest: Vec<&str> = people[1..].to_vec();
    let r = round_idx % rest.len();
    let mut rotated = rest[r..].to_vec();
    rotated.extend_from_slice(&rest[..r]);
    let mut circle = vec![people[0]];
    circle.extend(rotated);
    let mut out = Vec::new();
    for i in 0..(n / 2) {
        out.push((circle[i].to_string(), circle[n - 1 - i].to_string()));
    }
    out
}

pub fn unique_partners(people: &[&str], rounds: usize) -> HashMap<String, HashSet<String>> {
    let mut seen: HashMap<String, HashSet<String>> =
        people.iter().map(|p| ((*p).to_string(), HashSet::new())).collect();
    for r in 0..rounds {
        for (a, b) in pairs_for_round(people, r) {
            seen.get_mut(&a).unwrap().insert(b.clone());
            seen.get_mut(&b).unwrap().insert(a);
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs() {
        let people = ["a", "b", "c", "d"];
        let p0 = pairs_for_round(&people, 0);
        assert_eq!(p0.len(), 2);
        let flat: HashSet<_> = p0.into_iter().flat_map(|(a, b)| [a, b]).collect();
        assert_eq!(flat.len(), 4);
    }

    #[test]
    fn spread() {
        let people = ["a", "b", "c", "d"];
        let seen = unique_partners(&people, 3);
        assert!(seen["a"].len() >= 2);
    }
}
