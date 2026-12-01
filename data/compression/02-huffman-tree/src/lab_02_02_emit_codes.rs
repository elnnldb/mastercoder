//! Lab 02-02 — Walk tree to assign bit-strings (0=left,1=right)

use crate::lab_02_01_freq_tree::{build_tree, Node};
use std::collections::HashMap;

pub fn assign_codes(root: &Node) -> HashMap<u8, String> {
    let mut map = HashMap::new();
    fn walk(n: &Node, prefix: String, map: &mut HashMap<u8, String>) {
        match n {
            Node::Leaf { sym, .. } => {
                let code = if prefix.is_empty() { "0".into() } else { prefix };
                map.insert(*sym, code);
            }
            Node::Internal { left, right, .. } => {
                walk(left, format!("{prefix}0"), map);
                walk(right, format!("{prefix}1"), map);
            }
        }
    }
    walk(root, String::new(), &mut map);
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_prefix_free_lengths() {
        let root = build_tree(&[(b'A', 3), (b'B', 1), (b'C', 1)]).unwrap();
        let codes = assign_codes(&root);
        assert_eq!(codes.len(), 3);
        // more frequent symbol should not have longer code than rarer ones combined check
        assert!(codes[&b'A'].len() <= codes[&b'B'].len());
        assert!(codes.values().all(|c| !c.is_empty()));
    }
}
