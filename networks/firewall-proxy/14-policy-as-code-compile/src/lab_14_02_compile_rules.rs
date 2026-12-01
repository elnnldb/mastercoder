//! Lab 14-02 — Compile IR into rule table
//!
//! **WHY:** IR must become an ordered executable rule table.
//! **WORKED EXAMPLE:** Compile lines → Vec of compiled rules; reject bad actions.
//! **HARD MODE:** Wipe; rebuild `compile_policy`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

use crate::lab_14_01_yaml_ir_parse::{parse_ir_line, IrRule};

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_table() {
        let src = "# policy\nallow tcp dst_port=443 id=web\ndeny tcp dst_port=23 id=telnet\n";
        let table = compile_policy(src).unwrap();
        assert_eq!(table.len(), 2);
        assert_eq!(table[0].action, CompiledAction::Allow);
        assert_eq!(table[1].id, "telnet");
    }

    #[test]
    fn bad_action() {
        let err = compile_policy("drop tcp dst_port=1 id=x").unwrap_err();
        assert_eq!(err, CompileError::BadAction("drop".into()));
    }
}
