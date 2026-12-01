//! Lab 09-02 — Safety interlock chain (all must be true)
//! Failure modes: open-link · empty-chain · bypass-label

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interlock { pub name: String, pub closed: bool }

pub fn chain_ok(links: &[Interlock]) -> Result<(), &'static str> {
    if links.is_empty() { return Err("empty-chain"); }
    for l in links {
        if l.name.is_empty() { return Err("empty-name"); }
        if l.name == "bypass" { return Err("bypass-label"); }
        if !l.closed { return Err("open-link"); }
    }
    Ok(())
}

pub fn energize_permitted(links: &[Interlock], estop: bool) -> Result<(), &'static str> {
    if estop { return Err("estop"); }
    chain_ok(links)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_all_closed() {
        let ok = [Interlock { name: "gate".into(), closed: true }, Interlock { name: "guard".into(), closed: true }];
        assert!(energize_permitted(&ok, false).is_ok());
        let bad = [Interlock { name: "gate".into(), closed: false }];
        assert_eq!(chain_ok(&bad), Err("open-link"));
        assert_eq!(chain_ok(&[Interlock { name: "bypass".into(), closed: true }]), Err("bypass-label"));
    }
}
