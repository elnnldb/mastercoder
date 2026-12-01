//! Lab 12-01 — AI-assisted commit attribution
//!
//! **WHY:** AI-assisted code needs attribution for SBOM / provenance linkage.
//! **WORKED EXAMPLE:** AttributionRecord with tool id, prompt hash, human author.
//! **HARD MODE:** Wipe; rebuild AttributionRecord + validate_attribution.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributionRecord {
    pub human_author: String,
    pub ai_tool_id: String,
    pub prompt_hash: String,
    pub ai_assisted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrError {
    MissingAuthor,
    MissingToolWhenAssisted,
    MissingPromptHashWhenAssisted,
}

pub fn validate_attribution(r: &AttributionRecord) -> Result<(), AttrError> {
    if r.human_author.trim().is_empty() {
        return Err(AttrError::MissingAuthor);
    }
    if r.ai_assisted {
        if r.ai_tool_id.trim().is_empty() {
            return Err(AttrError::MissingToolWhenAssisted);
        }
        if r.prompt_hash.trim().is_empty() {
            return Err(AttrError::MissingPromptHashWhenAssisted);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assisted_requires_fields() {
        let bad = AttributionRecord {
            human_author: "dev".into(),
            ai_tool_id: "".into(),
            prompt_hash: "".into(),
            ai_assisted: true,
        };
        assert_eq!(
            validate_attribution(&bad),
            Err(AttrError::MissingToolWhenAssisted)
        );
    }

    #[test]
    fn human_only_ok() {
        let r = AttributionRecord {
            human_author: "dev".into(),
            ai_tool_id: "".into(),
            prompt_hash: "".into(),
            ai_assisted: false,
        };
        assert!(validate_attribution(&r).is_ok());
    }
}
