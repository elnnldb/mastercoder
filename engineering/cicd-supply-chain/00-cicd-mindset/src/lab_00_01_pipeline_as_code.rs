//! Lab 00-01 — pipeline as code
//!
//! **WHY:** Pipeline definition is code under review — not click-ops.
//! **WORKED EXAMPLE:** Model a PipelineSpec as versioned stages.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineSpec {
    pub id: String,
    pub version: String,
    pub stages: Vec<String>,
}

pub fn is_pipeline_as_code(spec: &PipelineSpec) -> bool {
    !spec.id.is_empty() && !spec.version.is_empty() && !spec.stages.is_empty()
}

pub fn stage_count(spec: &PipelineSpec) -> usize {
    spec.stages.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_spec_is_pac() {
        let s = PipelineSpec {
            id: "release".into(),
            version: "1.0.0".into(),
            stages: vec!["build".into(), "test".into()],
        };
        assert!(is_pipeline_as_code(&s));
        assert_eq!(stage_count(&s), 2);
    }

    #[test]
    fn empty_stages_not_pac() {
        let s = PipelineSpec {
            id: "x".into(),
            version: "1".into(),
            stages: vec![],
        };
        assert!(!is_pipeline_as_code(&s));
    }
}

