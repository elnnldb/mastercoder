//! Host header → upstream healthy pool pick.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member { pub id: String, pub healthy: bool, pub weight: u32 }

#[derive(Debug, Clone)]
pub struct Pool { pub host: String, pub members: Vec<Member>, pub rr: usize }

impl Pool {
    pub fn next_healthy(&mut self) -> Result<&Member, &'static str> {
        if self.members.is_empty() { return Err("empty-pool"); }
        let n = self.members.len();
        for _ in 0..n {
            let i = self.rr % n;
            self.rr = self.rr.wrapping_add(1);
            if self.members[i].healthy && self.members[i].weight > 0 {
                return Ok(&self.members[i]);
            }
        }
        Err("no-healthy")
    }
}

pub fn route<'a>(pools: &'a mut [Pool], host: &str) -> Result<&'a Member, &'static str> {
    if host.trim().is_empty() { return Err("empty-host"); }
    let pool = pools.iter_mut().find(|p| p.host.eq_ignore_ascii_case(host)).ok_or("unknown-host")?;
    pool.next_healthy()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_unhealthy() {
        let mut pools = vec![Pool {
            host: "api.example".into(),
            members: vec![
                Member { id: "a".into(), healthy: false, weight: 1 },
                Member { id: "b".into(), healthy: true, weight: 1 },
            ],
            rr: 0,
        }];
        assert_eq!(route(&mut pools, "api.example").unwrap().id, "b");
    }

    #[test]
    fn unknown_and_all_down() {
        let mut pools = vec![Pool {
            host: "api.example".into(),
            members: vec![Member { id: "a".into(), healthy: false, weight: 1 }],
            rr: 0,
        }];
        assert_eq!(route(&mut pools, "nope"), Err("unknown-host"));
        assert_eq!(route(&mut pools, "api.example"), Err("no-healthy"));
    }
}
