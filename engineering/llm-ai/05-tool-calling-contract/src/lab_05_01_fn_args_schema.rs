//! Lab 05-01 — Function name / args schema
//!
//! **WHY:** Tool calls are contracts: name + typed args before execution.
//! **WORKED EXAMPLE:** Validate ToolCall against ToolSpec.
//! **HARD MODE:** Wipe; rebuild validate_call.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgSpec {
    pub name: String,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolSpec {
    pub name: String,
    pub args: Vec<ArgSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    pub name: String,
    pub args: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallError {
    UnknownArg,
    MissingRequired,
    NameMismatch,
}

pub fn validate_call(spec: &ToolSpec, call: &ToolCall) -> Result<(), CallError> {
    if call.name != spec.name {
        return Err(CallError::NameMismatch);
    }
    for (k, _) in &call.args {
        if !spec.args.iter().any(|a| a.name == *k) {
            return Err(CallError::UnknownArg);
        }
    }
    for a in &spec.args {
        if a.required && !call.args.iter().any(|(k, _)| k == &a.name) {
            return Err(CallError::MissingRequired);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search_spec() -> ToolSpec {
        ToolSpec {
            name: "search".into(),
            args: vec![
                ArgSpec {
                    name: "q".into(),
                    required: true,
                },
                ArgSpec {
                    name: "limit".into(),
                    required: false,
                },
            ],
        }
    }

    #[test]
    fn valid_call() {
        let call = ToolCall {
            name: "search".into(),
            args: vec![("q".into(), "rust".into())],
        };
        assert!(validate_call(&search_spec(), &call).is_ok());
    }

    #[test]
    fn missing_required() {
        let call = ToolCall {
            name: "search".into(),
            args: vec![],
        };
        assert_eq!(
            validate_call(&search_spec(), &call),
            Err(CallError::MissingRequired)
        );
    }

    #[test]
    fn unknown_arg() {
        let call = ToolCall {
            name: "search".into(),
            args: vec![("q".into(), "x".into()), ("hack".into(), "1".into())],
        };
        assert_eq!(
            validate_call(&search_spec(), &call),
            Err(CallError::UnknownArg)
        );
    }
}
