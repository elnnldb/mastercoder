//! Lab 15-02 — AST nodes in arena
//!
//! **WHY:** Nodes reference arena ids instead of Box/String everywhere.
//! **WORKED EXAMPLE:** Eq node with field/value StrIds.
//! **HARD MODE:** Wipe; rebuild arena AST.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Atom(StrId),
    Eq { field: StrId, value: StrId },
    And(NodeId, NodeId),
}

#[derive(Debug, Default)]
pub struct AstArena {
    strings: Vec<String>,
    nodes: Vec<Node>,
}

impl AstArena {
    pub fn str(&mut self, s: impl Into<String>) -> StrId {
        let id = StrId(self.strings.len());
        self.strings.push(s.into());
        id
    }

    pub fn node(&mut self, n: Node) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(n);
        id
    }

    pub fn get_str(&self, id: StrId) -> &str {
        &self.strings[id.0]
    }

    pub fn get_node(&self, id: NodeId) -> &Node {
        &self.nodes[id.0]
    }
}

pub fn build_eq(arena: &mut AstArena, field: &str, value: &str) -> NodeId {
    let f = arena.str(field);
    let v = arena.str(value);
    arena.node(Node::Eq { field: f, value: v })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_in_arena() {
        let mut a = AstArena::default();
        let n = build_eq(&mut a, "project", "DEMO");
        match a.get_node(n) {
            Node::Eq { field, value } => {
                assert_eq!(a.get_str(*field), "project");
                assert_eq!(a.get_str(*value), "DEMO");
            }
            _ => panic!("expected Eq"),
        }
    }
}
