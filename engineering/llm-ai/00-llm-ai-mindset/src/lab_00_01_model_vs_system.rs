//! Lab 00-01 — Model vs system
//!
//! **WHY:** The model is a component; the product is the surrounding system
//! (prompts, tools, RAG, eval, safety, budgets).
//! **WORKED EXAMPLE:** Classify concerns as model-owned vs system-owned.
//! **HARD MODE:** Wipe; rebuild ownership map.
//! **SAFETY:** Teach engineering around LLMs — not jailbreaks or bypasses.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Model,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concern {
    NextTokenPrediction,
    PromptTemplateVersion,
    ToolAllowlist,
    RagChunkOverlap,
    EvalGoldenGate,
    PiiRedact,
    CostBudget,
    WeightTraining,
}

pub fn owns(concern: Concern) -> Owner {
    match concern {
        Concern::NextTokenPrediction | Concern::WeightTraining => Owner::Model,
        Concern::PromptTemplateVersion
        | Concern::ToolAllowlist
        | Concern::RagChunkOverlap
        | Concern::EvalGoldenGate
        | Concern::PiiRedact
        | Concern::CostBudget => Owner::System,
    }
}

pub fn is_system_engineering(concern: Concern) -> bool {
    owns(concern) == Owner::System
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_owns_prediction() {
        assert_eq!(owns(Concern::NextTokenPrediction), Owner::Model);
        assert!(!is_system_engineering(Concern::WeightTraining));
    }

    #[test]
    fn system_owns_safety_and_eval() {
        assert_eq!(owns(Concern::PiiRedact), Owner::System);
        assert_eq!(owns(Concern::EvalGoldenGate), Owner::System);
        assert!(is_system_engineering(Concern::ToolAllowlist));
    }

    #[test]
    fn system_owns_prompts_and_budgets() {
        assert_eq!(owns(Concern::PromptTemplateVersion), Owner::System);
        assert_eq!(owns(Concern::CostBudget), Owner::System);
        assert_eq!(owns(Concern::RagChunkOverlap), Owner::System);
    }
}
