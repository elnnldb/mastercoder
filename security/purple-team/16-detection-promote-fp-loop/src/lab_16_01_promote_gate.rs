//! Lab 16-01 — Candidate Sigma/YARA-like rule → staging → prod promote gate
//!
//! **WHY:** Rules must stage before prod; promote is an explicit gate, not a copy.
//! **WORKED EXAMPLE:** draft → staging → promote → prod; skip staging fails.
//! **HARD MODE:** Wipe; rebuild `PromotePipeline::promote`.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleStage {
    Candidate,
    Staging,
    Prod,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectionRule {
    pub id: String,
    pub pattern: String, // Sigma/YARA-like field sketch
    pub stage: RuleStage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromoteError {
    NotInStaging,
    AlreadyProd,
}

#[derive(Debug, Default)]
pub struct PromotePipeline {
    pub staging: Vec<DetectionRule>,
    pub prod: Vec<DetectionRule>,
}

impl PromotePipeline {
    pub fn submit_candidate(&mut self, id: impl Into<String>, pattern: impl Into<String>) {
        self.staging.push(DetectionRule {
            id: id.into(),
            pattern: pattern.into(),
            stage: RuleStage::Staging,
        });
    }

    pub fn promote(&mut self, rule_id: &str) -> Result<(), PromoteError> {
        if self.prod.iter().any(|r| r.id == rule_id) {
            return Err(PromoteError::AlreadyProd);
        }
        let idx = self
            .staging
            .iter()
            .position(|r| r.id == rule_id)
            .ok_or(PromoteError::NotInStaging)?;
        let mut rule = self.staging.remove(idx);
        rule.stage = RuleStage::Prod;
        self.prod.push(rule);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_stage_then_promote() {
        let mut p = PromotePipeline::default();
        p.submit_candidate("DET-1", "event:auth_fail detail:mfa");
        assert_eq!(p.staging[0].stage, RuleStage::Staging);
        p.promote("DET-1").unwrap();
        assert!(p.staging.is_empty());
        assert_eq!(p.prod[0].stage, RuleStage::Prod);
        assert_eq!(p.prod[0].id, "DET-1");
    }

    #[test]
    fn promote_without_staging_fails() {
        let mut p = PromotePipeline::default();
        assert_eq!(p.promote("MISSING").unwrap_err(), PromoteError::NotInStaging);
    }
}
