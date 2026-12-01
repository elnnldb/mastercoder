//! Lab 00-01 — Compiler pipeline stages
//!
//! **WHY:** Schema codegen is a compiler: schema text → AST → IR → emit. Own the stages.
//! **WORKED EXAMPLE:** "schema" → Ast → Ir → "rust" artifact.
//! **HARD MODE:** Wipe; rebuild stage enum + run_pipeline without looking.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    SchemaText,
    Ast,
    Ir,
    Emit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    pub stage: Stage,
    pub payload: String,
}

/// Advance one stage; Emit is terminal.
pub fn next_stage(s: Stage) -> Option<Stage> {
    match s {
        Stage::SchemaText => Some(Stage::Ast),
        Stage::Ast => Some(Stage::Ir),
        Stage::Ir => Some(Stage::Emit),
        Stage::Emit => None,
    }
}

/// Toy pipeline: each stage wraps prior payload.
pub fn run_pipeline(schema: &str, target: &str) -> Vec<Artifact> {
    let mut out = vec![Artifact {
        stage: Stage::SchemaText,
        payload: schema.to_string(),
    }];
    let mut stage = Stage::SchemaText;
    while let Some(n) = next_stage(stage) {
        let prev = out.last().unwrap().payload.clone();
        let payload = match n {
            Stage::Ast => format!("ast({prev})"),
            Stage::Ir => format!("ir({prev})"),
            Stage::Emit => format!("{target}::{prev}"),
            Stage::SchemaText => unreachable!(),
        };
        out.push(Artifact { stage: n, payload });
        stage = n;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_linear() {
        assert_eq!(next_stage(Stage::SchemaText), Some(Stage::Ast));
        assert_eq!(next_stage(Stage::Ast), Some(Stage::Ir));
        assert_eq!(next_stage(Stage::Ir), Some(Stage::Emit));
        assert_eq!(next_stage(Stage::Emit), None);
    }

    #[test]
    fn pipeline_ends_at_emit() {
        let arts = run_pipeline("Mod DEFINITIONS", "rust");
        assert_eq!(arts.len(), 4);
        assert_eq!(arts[0].stage, Stage::SchemaText);
        assert_eq!(arts[3].stage, Stage::Emit);
        assert!(arts[3].payload.starts_with("rust::"));
    }
}
