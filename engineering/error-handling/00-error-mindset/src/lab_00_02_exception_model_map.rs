//! Lab 00-02 — Exception model map (host)
//!
//! **WHY:** Teams porting from try/catch often wrap everything or nothing.
//! **WORKED EXAMPLE:** Map language constructs → policy actions.
//! **HARD MODE:** Rebuild; unknown constructs fail closed.
//!
//! Failure modes: unknown-construct · catch-all-swallow · missing-rethrow

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyAction {
    ReturnResult,
    Propagate,
    AbortProcess,
    Forbidden,
}

pub fn map_construct(name: &str) -> Result<PolicyAction, &'static str> {
    match name {
        "Result::Err" | "errno" | "checked-exception" => Ok(PolicyAction::ReturnResult),
        "rethrow" | "try-finally-cleanup" => Ok(PolicyAction::Propagate),
        "abort" | "std::terminate" | "panic-abort" => Ok(PolicyAction::AbortProcess),
        "catch-all-empty" | "unwrap" | "except-pass" => Ok(PolicyAction::Forbidden),
        "" => Err("empty-construct"),
        _ => Err("unknown-construct"),
    }
}

pub fn score_policy(actions: &[PolicyAction]) -> Result<u32, &'static str> {
    if actions.is_empty() {
        return Err("empty-policy");
    }
    let mut score = 0u32;
    for a in actions {
        match a {
            PolicyAction::Forbidden => return Err("forbidden-action"),
            PolicyAction::ReturnResult => score = score.saturating_add(2),
            PolicyAction::Propagate => score = score.saturating_add(1),
            PolicyAction::AbortProcess => score = score.saturating_add(3),
        }
    }
    Ok(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_common_constructs() {
        assert_eq!(map_construct("Result::Err").unwrap(), PolicyAction::ReturnResult);
        assert_eq!(map_construct("catch-all-empty").unwrap(), PolicyAction::Forbidden);
        assert_eq!(map_construct("panic-abort").unwrap(), PolicyAction::AbortProcess);
    }

    #[test]
    fn unknown_closed() {
        assert_eq!(map_construct("magic"), Err("unknown-construct"));
        assert_eq!(map_construct(""), Err("empty-construct"));
    }

    #[test]
    fn policy_rejects_forbidden() {
        assert_eq!(
            score_policy(&[PolicyAction::ReturnResult, PolicyAction::Forbidden]),
            Err("forbidden-action")
        );
        assert_eq!(
            score_policy(&[PolicyAction::ReturnResult, PolicyAction::Propagate]).unwrap(),
            3
        );
    }
}
