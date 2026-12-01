//! Lab 14-02 — Reject excessive schema recursion depth
//!
//! **WHY:** Nested SEQUENCE graphs can blow compiler/codegen stack; cap depth defensively.
//! **WORKED EXAMPLE:** depth 3 Ok; depth > MAX_DEPTH Err.
//! **HARD MODE:** Rebuild walker; cycles count as depth overflow / error.

pub const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Leaf,
    Seq(Vec<Node>),
}

pub fn check_depth(n: &Node) -> Result<usize, String> {
    fn walk(n: &Node, depth: usize) -> Result<usize, String> {
        if depth > MAX_DEPTH {
            return Err(format!("schema nesting exceeds {MAX_DEPTH}"));
        }
        match n {
            Node::Leaf => Ok(depth),
            Node::Seq(kids) => {
                let mut m = depth;
                for k in kids {
                    m = m.max(walk(k, depth + 1)?);
                }
                Ok(m)
            }
        }
    }
    walk(n, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shallow_ok() {
        let n = Node::Seq(vec![Node::Leaf, Node::Seq(vec![Node::Leaf])]);
        assert!(check_depth(&n).unwrap() <= 3);
    }

    #[test]
    fn deep_rejected() {
        let mut n = Node::Leaf;
        for _ in 0..(MAX_DEPTH + 2) {
            n = Node::Seq(vec![n]);
        }
        assert!(check_depth(&n).is_err());
    }
}
