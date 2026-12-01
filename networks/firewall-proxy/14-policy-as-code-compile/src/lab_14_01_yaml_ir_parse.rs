//! Lab 14-01 — Parse YAML-like policy IR lines
//!
//! **WHY:** Policy-as-code starts as a simple IR before compile.
//! **WORKED EXAMPLE:** Parse `allow tcp dst_port=443 id=web`.
//! **HARD MODE:** Wipe; rebuild `parse_ir_line`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrRule {
    pub action: String,
    pub proto: String,
    pub dst_port: u16,
    pub id: String,
}

pub fn parse_ir_line(line: &str) -> Option<IrRule> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let mut parts = line.split_whitespace();
    let action = parts.next()?.to_string();
    let proto = parts.next()?.to_string();
    let mut dst_port = None;
    let mut id = None;
    for tok in parts {
        if let Some(v) = tok.strip_prefix("dst_port=") {
            dst_port = Some(v.parse().ok()?);
        } else if let Some(v) = tok.strip_prefix("id=") {
            id = Some(v.to_string());
        }
    }
    Some(IrRule {
        action,
        proto,
        dst_port: dst_port?,
        id: id?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rule() {
        let r = parse_ir_line("allow tcp dst_port=443 id=web").unwrap();
        assert_eq!(r.action, "allow");
        assert_eq!(r.proto, "tcp");
        assert_eq!(r.dst_port, 443);
        assert_eq!(r.id, "web");
    }

    #[test]
    fn skips_comments() {
        assert!(parse_ir_line("# comment").is_none());
        assert!(parse_ir_line("").is_none());
    }
}
