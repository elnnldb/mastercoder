//! Lab 08-02 — Upstream pool pick
//!
//! **WHY:** Pools provide redundancy; pick next healthy member.
//! **WORKED EXAMPLE:** Round-robin among healthy backends.
//! **HARD MODE:** Wipe; rebuild `UpstreamPool::next`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub id: String,
    pub healthy: bool,
}

#[derive(Debug)]
pub struct UpstreamPool {
    pub members: Vec<Member>,
    cursor: usize,
}

impl UpstreamPool {
    pub fn new(members: Vec<Member>) -> Self {
        Self { members, cursor: 0 }
    }

    pub fn next(&mut self) -> Option<&Member> {
        if self.members.is_empty() {
            return None;
        }
        let n = self.members.len();
        for i in 0..n {
            let idx = (self.cursor + i) % n;
            if self.members[idx].healthy {
                self.cursor = (idx + 1) % n;
                return Some(&self.members[idx]);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_unhealthy() {
        let mut pool = UpstreamPool::new(vec![
            Member {
                id: "a".into(),
                healthy: false,
            },
            Member {
                id: "b".into(),
                healthy: true,
            },
            Member {
                id: "c".into(),
                healthy: true,
            },
        ]);
        assert_eq!(pool.next().unwrap().id, "b");
        assert_eq!(pool.next().unwrap().id, "c");
        assert_eq!(pool.next().unwrap().id, "b");
    }

    #[test]
    fn all_down() {
        let mut pool = UpstreamPool::new(vec![Member {
            id: "a".into(),
            healthy: false,
        }]);
        assert!(pool.next().is_none());
    }
}
