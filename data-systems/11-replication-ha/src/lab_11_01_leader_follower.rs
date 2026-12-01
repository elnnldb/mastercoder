//! Lab 11-01 — Leader / follower replication
//!
//! **WHY:** Writes hit the leader; followers catch up — lag is the HA tax.
//! **WORKED EXAMPLE:** write on leader; replicate; follower reads same value.
//! **HARD MODE:** Wipe; model async lag; teach read-your-writes.

use std::collections::HashMap;

pub struct Replica {
    pub name: String,
    pub data: HashMap<String, String>,
}

impl Replica {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), data: HashMap::new() }
    }
}

pub struct LeaderFollower {
    pub leader: Replica,
    pub followers: Vec<Replica>,
}

impl LeaderFollower {
    pub fn new(leader: Replica, followers: Vec<Replica>) -> Self {
        Self { leader, followers }
    }
    pub fn write(&mut self, key: &str, value: &str) {
        self.leader.data.insert(key.to_string(), value.to_string());
    }
    pub fn replicate(&mut self) {
        for f in &mut self.followers {
            f.data = self.leader.data.clone();
        }
    }
    pub fn read(&self, key: &str, from_leader: bool) -> Option<&String> {
        let src = if from_leader { &self.leader } else { &self.followers[0] };
        src.data.get(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replicate() {
        let mut lf = LeaderFollower::new(Replica::new("L"), vec![Replica::new("F1")]);
        lf.write("k", "v");
        assert!(lf.read("k", false).is_none());
        lf.replicate();
        assert_eq!(lf.read("k", false).map(|s| s.as_str()), Some("v"));
    }
}

