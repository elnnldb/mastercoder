//! Lab 12-01 — Accessible alternative challenge types
//! Failure modes: unknown-type · empty · visual-only-forced

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChalType { VisualText, Audio, LogicalQuestion, Pow }

pub fn parse_type(s: &str) -> Result<ChalType, &'static str> {
    match s {
        "visual" => Ok(ChalType::VisualText),
        "audio" => Ok(ChalType::Audio),
        "logic" => Ok(ChalType::LogicalQuestion),
        "pow" => Ok(ChalType::Pow),
        "" => Err("empty"),
        _ => Err("unknown-type"),
    }
}

pub fn offer_alternatives(prefer_non_visual: bool) -> Result<Vec<ChalType>, &'static str> {
    if prefer_non_visual {
        Ok(vec![ChalType::Audio, ChalType::LogicalQuestion, ChalType::Pow])
    } else {
        Ok(vec![ChalType::VisualText, ChalType::Audio, ChalType::LogicalQuestion])
    }
}

pub fn reject_visual_only_policy(types: &[ChalType]) -> Result<(), &'static str> {
    if types.len() == 1 && types[0] == ChalType::VisualText {
        return Err("visual-only-forced");
    }
    if types.is_empty() { return Err("empty"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alts() {
        let a = offer_alternatives(true).unwrap();
        assert!(a.contains(&ChalType::Audio));
        assert_eq!(reject_visual_only_policy(&[ChalType::VisualText]), Err("visual-only-forced"));
        assert!(reject_visual_only_policy(&a).is_ok());
    }
}
