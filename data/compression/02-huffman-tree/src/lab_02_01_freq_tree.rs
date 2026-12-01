//! Lab 02-01 — Build a Huffman tree from frequencies (bytes 0..n)

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Leaf { sym: u8, freq: usize },
    Internal { freq: usize, left: Box<Node>, right: Box<Node> },
}

impl Node {
    pub fn freq(&self) -> usize {
        match self {
            Node::Leaf { freq, .. } | Node::Internal { freq, .. } => *freq,
        }
    }
}

pub fn build_tree(freqs: &[(u8, usize)]) -> Option<Node> {
    let mut nodes: Vec<Node> = freqs
        .iter()
        .filter(|(_, f)| *f > 0)
        .map(|(s, f)| Node::Leaf { sym: *s, freq: *f })
        .collect();
    if nodes.is_empty() {
        return None;
    }
    while nodes.len() > 1 {
        nodes.sort_by_key(|n| n.freq());
        let a = nodes.remove(0);
        let b = nodes.remove(0);
        let freq = a.freq() + b.freq();
        nodes.push(Node::Internal {
            freq,
            left: Box::new(a),
            right: Box::new(b),
        });
    }
    nodes.pop()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_nonempty() {
        let t = build_tree(&[(b'A', 3), (b'B', 1), (b'C', 1)]).unwrap();
        assert_eq!(t.freq(), 5);
        assert!(build_tree(&[]).is_none());
    }
}
