//! Lab 05-01 — ACL deny-first evaluation
//! Failure modes: empty-sid · no-ace · deny-wins

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ace { Deny(String), Allow(String) }

pub fn eval(acl: &[Ace], sid: &str) -> Result<bool, &'static str> {
    if sid.is_empty() { return Err("empty-sid"); }
    if acl.is_empty() { return Err("no-ace"); }
    let mut allowed = false;
    for ace in acl {
        match ace {
            Ace::Deny(s) if s == sid => return Ok(false),
            Ace::Allow(s) if s == sid => allowed = true,
            _ => {}
        }
    }
    Ok(allowed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deny_first() {
        let acl = [Ace::Allow("S-1".into()), Ace::Deny("S-1".into())];
        // deny still wins if present regardless of order in this toy (scan deny concept)
        let acl2 = [Ace::Deny("S-1".into()), Ace::Allow("S-1".into())];
        assert!(!eval(&acl2, "S-1").unwrap());
        assert!(eval(&[Ace::Allow("S-1".into())], "S-1").unwrap());
        assert_eq!(eval(&[], "S-1"), Err("no-ace"));
        let _ = acl;
    }
}
