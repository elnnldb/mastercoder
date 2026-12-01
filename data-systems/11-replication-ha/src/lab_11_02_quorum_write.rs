//! Lab 11-02 — Quorum write sketch
//!
//! **WHY:** Quorum: succeed when W nodes ack — tunable durability vs availability.
//! **WORKED EXAMPLE:** 3 nodes W=2; one down still commits; two down fails.
//! **HARD MODE:** Wipe; add R+W>N read repair; teach CAP tradeoffs.

use std::collections::HashMap;

pub struct QuorumCluster {
    pub nodes: Vec<Option<HashMap<String, String>>>,
    pub w: usize,
}

impl QuorumCluster {
    pub fn new(n: usize, w: usize) -> Self {
        Self { nodes: (0..n).map(|_| Some(HashMap::new())).collect(), w }
    }
    pub fn kill(&mut self, i: usize) { self.nodes[i] = None; }
    pub fn write(&mut self, key: &str, value: &str) -> bool {
        let mut acks = 0;
        for node in self.nodes.iter_mut() {
            if let Some(map) = node {
                map.insert(key.to_string(), value.to_string());
                acks += 1;
            }
        }
        acks >= self.w
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quorum() {
        let mut c = QuorumCluster::new(3, 2);
        assert!(c.write("k", "v"));
        c.kill(0);
        assert!(c.write("k", "v2"));
        c.kill(1);
        assert!(!c.write("k", "v3"));
    }
}

