//! Lab 04-01 — Dangerous sink detection (toy AST)
//!
//! **WHY:** SAST gates flag dangerous sinks before merge — defensive findings only.
//! **WORKED EXAMPLE:** Call(exec, ...) and Call(eval, ...) are HIGH sinks.
//! **HARD MODE:** Rebuild detector from Node enum alone.
//! DEFENSIVE ONLY — no exploit payloads.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Ident(String),
    Call { callee: String, args: Vec<Node> },
    Literal(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub sink: String,
    pub severity: &'static str,
}

fn dangerous(name: &str) -> Option<&'static str> {
    match name {
        "exec" | "system" | "eval" => Some("HIGH"),
        "innerHTML" | "dangerouslySetInnerHTML" => Some("MEDIUM"),
        _ => None,
    }
}

pub fn scan(node: &Node) -> Vec<Finding> {
    let mut out = Vec::new();
    match node {
        Node::Call { callee, args } => {
            if let Some(sev) = dangerous(callee) {
                out.push(Finding {
                    sink: callee.clone(),
                    severity: sev,
                });
            }
            for a in args {
                out.extend(scan(a));
            }
        }
        Node::Ident(_) | Node::Literal(_) => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_exec() {
        let ast = Node::Call {
            callee: "exec".into(),
            args: vec![Node::Literal("echo hi".into())],
        };
        let f = scan(&ast);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity, "HIGH");
    }

    #[test]
    fn nested_eval() {
        let ast = Node::Call {
            callee: "wrapper".into(),
            args: vec![Node::Call {
                callee: "eval".into(),
                args: vec![Node::Ident("user_input".into())],
            }],
        };
        let f = scan(&ast);
        assert!(f.iter().any(|x| x.sink == "eval"));
    }

    #[test]
    fn safe_call_clean() {
        let ast = Node::Call {
            callee: "println".into(),
            args: vec![Node::Literal("ok".into())],
        };
        assert!(scan(&ast).is_empty());
    }
}
