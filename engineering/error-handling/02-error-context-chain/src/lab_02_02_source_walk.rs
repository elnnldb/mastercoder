//! Lab 02-02 — Walk source chain for metrics
//!
//! **WHY:** Alerting needs the leaf code, not the outermost wrapper text.
//! **WORKED EXAMPLE:** Walk causes; collect codes; detect cycles.
//! **HARD MODE:** Cycle detection required.
//!
//! Failure modes: cycle · empty-chain · code-missing

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub code: String,
    pub next: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Chain {
    pub nodes: Vec<Node>,
    pub head: usize,
}

impl Chain {
    pub fn walk_codes(&self) -> Result<Vec<String>, &'static str> {
        if self.nodes.is_empty() {
            return Err("empty-chain");
        }
        if self.head >= self.nodes.len() {
            return Err("bad-head");
        }
        let mut out = Vec::new();
        let mut seen = vec![false; self.nodes.len()];
        let mut i = self.head;
        loop {
            if seen[i] {
                return Err("cycle");
            }
            seen[i] = true;
            let n = &self.nodes[i];
            if n.code.trim().is_empty() {
                return Err("code-missing");
            }
            out.push(n.code.clone());
            match n.next {
                Some(nxt) if nxt < self.nodes.len() => i = nxt,
                Some(_) => return Err("bad-next"),
                None => break,
            }
        }
        Ok(out)
    }
}

pub fn leaf_code_owned(chain: &Chain) -> Result<String, &'static str> {
    let codes = chain.walk_codes()?;
    codes.last().cloned().ok_or("empty-chain")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_to_leaf() {
        let c = Chain {
            nodes: vec![
                Node {
                    code: "API".into(),
                    next: Some(1),
                },
                Node {
                    code: "DB".into(),
                    next: Some(2),
                },
                Node {
                    code: "TIMEOUT".into(),
                    next: None,
                },
            ],
            head: 0,
        };
        assert_eq!(c.walk_codes().unwrap(), vec!["API", "DB", "TIMEOUT"]);
        assert_eq!(leaf_code_owned(&c).unwrap(), "TIMEOUT");
    }

    #[test]
    fn cycle_closed() {
        let c = Chain {
            nodes: vec![
                Node {
                    code: "A".into(),
                    next: Some(1),
                },
                Node {
                    code: "B".into(),
                    next: Some(0),
                },
            ],
            head: 0,
        };
        assert_eq!(c.walk_codes(), Err("cycle"));
    }

    #[test]
    fn empty_closed() {
        let c = Chain {
            nodes: vec![],
            head: 0,
        };
        assert_eq!(c.walk_codes(), Err("empty-chain"));
    }
}
