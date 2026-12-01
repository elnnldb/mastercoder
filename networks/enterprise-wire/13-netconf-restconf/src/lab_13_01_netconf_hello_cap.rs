//! Lab 13-01 — NETCONF hello capabilities (RFC 6241)
//!
//! **WHY:** Huge capability lists blow budgets; missing base capability is unsafe.
//! **WORKED EXAMPLE:** Count caps with max + intersect + require base URN.
//! **HARD MODE:** Wipe; rebuild count / intersect / requires_base.
//! DEFENSIVE / host façade only.

pub fn count_netconf_capabilities(xml: &str, max: usize) -> Result<usize, &'static str> {
    if xml.len() > 65_536 {
        return Err("oversize-hello");
    }
    let needle = "<capability>";
    let mut count = 0usize;
    let mut off = 0usize;
    while let Some(pos) = xml[off..].find(needle) {
        count += 1;
        if count > max {
            return Err("too-many-caps");
        }
        off += pos + needle.len();
    }
    Ok(count)
}

pub fn intersect<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<&'a str> {
    a.iter().copied().filter(|x| b.contains(x)).collect()
}

pub fn requires_base(caps: &[&str]) -> bool {
    caps.iter()
        .any(|c| c.contains("urn:ietf:params:netconf:base"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let x = "<hello><capabilities><capability>a</capability><capability>b</capability></capabilities></hello>";
        assert_eq!(count_netconf_capabilities(x, 8), Ok(2));
        assert_eq!(count_netconf_capabilities(x, 1), Err("too-many-caps"));
    }

    #[test]
    fn intersect_base() {
        let a = [
            "urn:ietf:params:netconf:base:1.1",
            "urn:ex:foo",
        ];
        let b = [
            "urn:ietf:params:netconf:base:1.1",
            "urn:ex:bar",
        ];
        let i = intersect(&a, &b);
        assert_eq!(i, vec!["urn:ietf:params:netconf:base:1.1"]);
        assert!(requires_base(&i));
        assert!(!requires_base(&["urn:ex:foo"]));
    }
}
