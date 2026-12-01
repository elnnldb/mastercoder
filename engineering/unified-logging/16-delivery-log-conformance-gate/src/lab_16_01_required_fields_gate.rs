//! Lab 16-01 — Required fields gate
//!
//! **WHY:** Ship only schemas that validate.
//! **WORKED EXAMPLE:** Gate fails on missing service.
//! **HARD MODE:** Wipe; rebuild conformance_gate.
//! **FIDELITY:** Release gate sketch for log contracts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SampleLog {
    pub ts: Option<u64>,
    pub level: Option<String>,
    pub msg: Option<String>,
    pub service: Option<String>,
    pub env: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Allow,
    Block,
}

pub fn required_fields_gate(samples: &[SampleLog]) -> Gate {
    for s in samples {
        if s.ts.is_none()
            || s.level.as_ref().map(|x| x.trim().is_empty()).unwrap_or(true)
            || s.msg.as_ref().map(|x| x.trim().is_empty()).unwrap_or(true)
            || s.service.as_ref().map(|x| x.trim().is_empty()).unwrap_or(true)
            || s.env.as_ref().map(|x| x.trim().is_empty()).unwrap_or(true)
        {
            return Gate::Block;
        }
    }
    if samples.is_empty() {
        return Gate::Block;
    }
    Gate::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_missing_service() {
        let samples = vec![SampleLog {
            ts: Some(1),
            level: Some("info".into()),
            msg: Some("ok".into()),
            service: None,
            env: Some("dev".into()),
        }];
        assert_eq!(required_fields_gate(&samples), Gate::Block);
    }

    #[test]
    fn allows_complete() {
        let samples = vec![SampleLog {
            ts: Some(1),
            level: Some("info".into()),
            msg: Some("ok".into()),
            service: Some("api".into()),
            env: Some("dev".into()),
        }];
        assert_eq!(required_fields_gate(&samples), Gate::Allow);
    }
}
