//! Lab 08-01 — ACL allow/deny evaluate
//!
//! **WHY:** Default deny; first matching rule wins with explicit precedence.
//! **WORKED EXAMPLE:** deny 10.0.0.5 then allow 10.0.0.0/24.
//! **HARD MODE:** Rebuild evaluator with default-deny.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone)]
pub struct Rule {
    pub action: &'static str, // allow|deny
    pub cidr: String,
    pub port: Option<u16>,
}

fn parse_ipv4(ip: &str) -> Option<u32> {
    let parts: Vec<_> = ip.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut n = 0u32;
    for p in parts {
        let o: u32 = p.parse().ok()?;
        if o > 255 {
            return None;
        }
        n = (n << 8) | o;
    }
    Some(n)
}

fn parse_cidr(cidr: &str) -> Option<(u32, u32)> {
    let (ip, prefix) = match cidr.split_once('/') {
        Some((i, p)) => (i, p.parse::<u32>().ok()?),
        None => (cidr, 32u32),
    };
    if prefix > 32 {
        return None;
    }
    let addr = parse_ipv4(ip)?;
    let mask = if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    };
    Some((addr & mask, mask))
}

pub fn evaluate(rules: &[Rule], ip: &str, port: u16) -> &'static str {
    let Some(addr) = parse_ipv4(ip) else {
        return "deny";
    };
    for r in rules {
        if let Some((net, mask)) = parse_cidr(&r.cidr) {
            if addr & mask == net && (r.port.is_none() || r.port == Some(port)) {
                return r.action;
            }
        }
    }
    "deny"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_deny() {
        assert_eq!(evaluate(&[], "1.2.3.4", 443), "deny");
    }

    #[test]
    fn first_match() {
        let rules = vec![
            Rule { action: "deny", cidr: "10.0.0.5/32".into(), port: Some(443) },
            Rule { action: "allow", cidr: "10.0.0.0/24".into(), port: Some(443) },
        ];
        assert_eq!(evaluate(&rules, "10.0.0.5", 443), "deny");
        assert_eq!(evaluate(&rules, "10.0.0.8", 443), "allow");
    }
}
