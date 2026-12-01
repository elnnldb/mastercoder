//! Lab 18-03 — Accounts merge style via Union-Find
//!
//! **Why this matters:** Union-find merges equivalence classes — emails here, users elsewhere —
//! then aggregate attributes by component root.
//!
//! **Worked example:** Shared `j@b.com` merges two John rows; separate `j@d.com` stays alone.
//!
//! **Complexity:** Nearly linear in total emails; sorting dominates output order.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::collections::{HashMap, HashSet};

/// accounts[i] = [name, email1, email2, ...]
/// Merge accounts sharing an email; return sorted emails per merged account
/// with name first. Outer order: sorted by first email.
pub fn accounts_merge(accounts: &[Vec<String>]) -> Vec<Vec<String>> {
    let mut email_to_idx: HashMap<&str, usize> = HashMap::new();
    let mut all_emails: Vec<String> = Vec::new();
    for acc in accounts {
        for e in acc.iter().skip(1) {
            if !email_to_idx.contains_key(e.as_str()) {
                email_to_idx.insert(e.as_str(), all_emails.len());
                all_emails.push(e.clone());
            }
        }
    }
    let m = all_emails.len();
    let mut parent: Vec<usize> = (0..m).collect();
    fn find(parent: &mut [usize], x: usize) -> usize {
        if parent[x] != x {
            parent[x] = find(parent, parent[x]);
        }
        parent[x]
    }
    let mut unite = |a: usize, b: usize, parent: &mut Vec<usize>| {
        let ra = find(parent, a);
        let rb = find(parent, b);
        if ra != rb {
            parent[rb] = ra;
        }
    };
    for acc in accounts {
        let emails: Vec<usize> = acc.iter().skip(1).map(|e| email_to_idx[e.as_str()]).collect();
        for i in 1..emails.len() {
            unite(emails[0], emails[i], &mut parent);
        }
    }
    let mut name_of: HashMap<usize, String> = HashMap::new();
    for acc in accounts {
        let emails: Vec<usize> = acc.iter().skip(1).map(|e| email_to_idx[e.as_str()]).collect();
        for &ei in &emails {
            let root = find(&mut parent, ei);
            name_of.entry(root).or_insert_with(|| acc[0].clone());
        }
    }
    let mut groups: HashMap<usize, HashSet<String>> = HashMap::new();
    for (i, email) in all_emails.iter().enumerate() {
        let root = find(&mut parent, i);
        groups.entry(root).or_default().insert(email.clone());
    }
    let mut out: Vec<Vec<String>> = Vec::new();
    for (root, emails) in groups {
        let mut row = vec![name_of.get(&root).cloned().unwrap_or_default()];
        let mut list: Vec<String> = emails.into_iter().collect();
        list.sort();
        row.extend(list);
        out.push(row);
    }
    out.sort_by(|a, b| a[1].cmp(&b[1]));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn merge() {
        let accounts = vec![
            s(&["John", "j@a.com", "j@b.com"]),
            s(&["John", "j@b.com", "j@c.com"]),
            s(&["Mary", "m@a.com"]),
            s(&["John", "j@d.com"]),
        ];
        let got = accounts_merge(&accounts);
        assert_eq!(
            got,
            vec![
                s(&["John", "j@a.com", "j@b.com", "j@c.com"]),
                s(&["John", "j@d.com"]),
                s(&["Mary", "m@a.com"]),
            ]
        );
    }
}