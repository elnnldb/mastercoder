//! Lab 12-02 — IRC params + trailing
//!
//! **WHY:** Middle params are space-separated; trailing starts with ':' and may contain spaces.
//! **WORKED EXAMPLE:** Parse rest into middles + optional trailing.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Params {
    pub middle: Vec<String>,
    pub trailing: Option<String>,
}

pub fn parse_params(rest: &str) -> Params {
    let rest = rest.trim();
    if rest.is_empty() {
        return Params {
            middle: vec![],
            trailing: None,
        };
    }
    if let Some(t) = rest.strip_prefix(':') {
        return Params {
            middle: vec![],
            trailing: Some(t.to_string()),
        };
    }
    if let Some((mids, trail)) = rest.split_once(" :") {
        let middle = mids
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();
        Params {
            middle,
            trailing: Some(trail.to_string()),
        }
    } else {
        Params {
            middle: rest.split_whitespace().map(|s| s.to_string()).collect(),
            trailing: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privmsg_shape() {
        let p = parse_params("#chan :hello world");
        assert_eq!(p.middle, vec!["#chan"]);
        assert_eq!(p.trailing.as_deref(), Some("hello world"));
    }

    #[test]
    fn middles_only() {
        let p = parse_params("#chan +i");
        assert_eq!(p.middle, vec!["#chan", "+i"]);
        assert!(p.trailing.is_none());
    }
}
