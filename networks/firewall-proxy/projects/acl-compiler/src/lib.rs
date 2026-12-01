//! Ordered ACL compile + first-match eval with default deny.
//! DEFENSIVE / AUTHORIZED LAB ONLY — synthetic policy data; no live firewall mutation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrRule {
    pub action: String,
    pub proto: String,
    pub dst_port: u16,
    pub id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompiledAction {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledRule {
    pub id: String,
    pub proto: String,
    pub dst_port: u16,
    pub action: CompiledAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    BadLine(String),
    BadAction(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub proto: String,
    pub dst_port: u16,
}

/// Parse YAML-like IR line: `allow tcp dst_port=443 id=web`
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

fn action_of(s: &str) -> Result<CompiledAction, CompileError> {
    match s {
        "allow" => Ok(CompiledAction::Allow),
        "deny" => Ok(CompiledAction::Deny),
        other => Err(CompileError::BadAction(other.into())),
    }
}

pub fn compile_policy(src: &str) -> Result<Vec<CompiledRule>, CompileError> {
    let mut out = Vec::new();
    for (i, line) in src.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let ir: IrRule = parse_ir_line(trimmed)
            .ok_or_else(|| CompileError::BadLine(format!("line {}", i + 1)))?;
        out.push(CompiledRule {
            id: ir.id,
            proto: ir.proto,
            dst_port: ir.dst_port,
            action: action_of(&ir.action)?,
        });
    }
    Ok(out)
}

fn rule_matches(rule: &CompiledRule, pkt: &Packet) -> bool {
    rule.proto == pkt.proto && rule.dst_port == pkt.dst_port
}

pub fn evaluate_first_match<'a>(
    rules: &'a [CompiledRule],
    pkt: &Packet,
) -> Option<&'a CompiledRule> {
    rules.iter().find(|r| rule_matches(r, pkt))
}

/// First-match with fail-closed default deny when nothing matches.
pub fn decide(rules: &[CompiledRule], pkt: &Packet) -> (Verdict, Option<String>) {
    match evaluate_first_match(rules, pkt) {
        Some(r) => {
            let v = match r.action {
                CompiledAction::Allow => Verdict::Allow,
                CompiledAction::Deny => Verdict::Deny,
            };
            (v, Some(r.id.clone()))
        }
        None => (Verdict::Deny, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POLICY: &str = r#"
# lab policy — synthetic only
allow tcp dst_port=443 id=web
deny tcp dst_port=23 id=telnet
allow udp dst_port=53 id=dns
"#;

    #[test]
    fn parses_and_skips_comments() {
        let r = parse_ir_line("allow tcp dst_port=443 id=web").unwrap();
        assert_eq!(r.action, "allow");
        assert_eq!(r.dst_port, 443);
        assert!(parse_ir_line("# comment").is_none());
    }

    #[test]
    fn compiles_ordered_table() {
        let table = compile_policy(POLICY).unwrap();
        assert_eq!(table.len(), 3);
        assert_eq!(table[0].action, CompiledAction::Allow);
        assert_eq!(table[0].id, "web");
        assert_eq!(table[1].id, "telnet");
        assert_eq!(table[1].action, CompiledAction::Deny);
    }

    #[test]
    fn bad_action_rejected() {
        let err = compile_policy("drop tcp dst_port=1 id=x").unwrap_err();
        assert_eq!(err, CompileError::BadAction("drop".into()));
    }

    #[test]
    fn first_match_wins() {
        let src = "allow tcp dst_port=443 id=web\ndeny tcp dst_port=443 id=later\n";
        let table = compile_policy(src).unwrap();
        let pkt = Packet {
            proto: "tcp".into(),
            dst_port: 443,
        };
        let hit = evaluate_first_match(&table, &pkt).unwrap();
        assert_eq!(hit.id, "web");
        let (v, id) = decide(&table, &pkt);
        assert_eq!(v, Verdict::Allow);
        assert_eq!(id.as_deref(), Some("web"));
    }

    #[test]
    fn default_deny_unmatched() {
        let table = compile_policy(POLICY).unwrap();
        let pkt = Packet {
            proto: "tcp".into(),
            dst_port: 8080,
        };
        let (v, id) = decide(&table, &pkt);
        assert_eq!(v, Verdict::Deny);
        assert!(id.is_none());
    }

    #[test]
    fn explicit_deny_match() {
        let table = compile_policy(POLICY).unwrap();
        let pkt = Packet {
            proto: "tcp".into(),
            dst_port: 23,
        };
        let (v, id) = decide(&table, &pkt);
        assert_eq!(v, Verdict::Deny);
        assert_eq!(id.as_deref(), Some("telnet"));
    }
}
